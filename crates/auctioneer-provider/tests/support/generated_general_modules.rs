//! The isolated child uses actual discovery and canonical fake factories.
//! Normal serving source never installs these synthetic declarations.

use auctioneer_provider::general;

pub(crate) fn assert_catalog_membership() {
    let owners = general::registrations();
    assert_eq!(
        owners.iter().map(|owner| owner.key).collect::<Vec<_>>(),
        [
            "fake_general_reader",
            "fake_general_receiver_writer",
            "fake_general_writer"
        ],
    );
    assert!(owners.iter().all(|owner| owner.key != "fake_sibling"));
}

#[cfg(test)]
mod tests {
    use super::assert_catalog_membership;
    use auctioneer_config::modules::{GeneralStage, Role};
    use auctioneer_config_data::types::MediaType;
    use auctioneer_core::config::module_settings::RuntimeModuleSettings;
    use auctioneer_exchange::{AuctionPlan, ResolvedAliases};
    use auctioneer_provider::analytics::{
        self, AnalyticsOutcome, AnalyticsRegistration, AnalyticsSummary,
    };
    use auctioneer_provider::catalog::{
        CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
        CatalogStorage, QualifiedCatalogContribution,
    };
    use auctioneer_provider::enrichment::{
        self, ContentContext, ContextualFacts, ContextualPatch, EnrichmentRegistration,
    };
    use auctioneer_provider::general::{
        self, AggregateActions, AggregateFacts, AuctionDecision, BidderActions, BidderFacts,
        BlockingAddition, CandidateFacts, FinalFacts, GeneralData, GeneralError, GeneralModule,
        GeneralPlan, Ipv4Fact, Precision, ProcessedActions, ProcessedFacts, RawResponseActions,
        RawResponseFacts, ReceiverDecision, ReceiverFacts, RequestedEntryFacts, RootBlocks,
    };
    use auctioneer_provider::module_resources::{
        GeneralStageCounts, ModuleApplicabilityDomain, ModuleContract, ModuleDemand,
        ModuleResourceEnvelope, ModuleResourceError, ModuleResourceRecord,
        ModuleResourceRequirements, QualifiedModuleResources,
    };
    use auctioneer_provider::module_settings::{ModulePolicy, validate_config};
    use auctioneer_provider::{
        BidderHttpResponse, CallBudget, ConfiguredEndpoint, EndpointRejectReason,
        ModuleConfigError, ModuleEndpointValidator, ModuleError, ModuleRequestConstruction,
        SinkLimits, SinkOutcome,
    };
    use auctioneer_runtime::CatalogResourceCosts;
    use serde_json::{Value, json, to_value};
    use std::collections::{BTreeMap, BTreeSet};
    use std::mem::size_of;
    use std::net::Ipv4Addr;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::ptr;
    use std::time::Duration;
    use validator::Validate as _;

    const ENRICHMENT_ENDPOINT: &str = "https://recipient.example.test/patch?role=enrichment";
    const ANALYTICS_ENDPOINT: &str = "https://recipient.example.test/report?role=analytics";

    // Arithmetic rows alone grant nothing. The separate native constructor
    // requires the closed corpus, reviewed identities and complete C/I/post rows.
    mod finite_fixture {
        use super::{ANALYTICS_ENDPOINT, ENRICHMENT_ENDPOINT, ModulePolicy, recipient_document};
        use auctioneer_config::modules::GeneralStages;
        use auctioneer_core::auction::AuctionResourceInputs;
        use auctioneer_core::config::AuctioneerAppConfig;
        use auctioneer_core::test_support::module_layouts;
        use auctioneer_exchange::construction_diagnostics::construction_diagnostic_costs;
        use auctioneer_exchange::response::{BidderResultBundle, ErrorEntry};
        use auctioneer_exchange::test_support::general_layouts;
        use auctioneer_openrtb::RequestHeaders;
        use auctioneer_openrtb::types::bid_request::{BidRequest, Imp};
        use auctioneer_privacy::{Component, HostRestrictions};
        use auctioneer_provider::BidderName;
        use auctioneer_provider::general::{
            CandidateFacts, GeneralPlan, GeneralRegistration, ImpressionFacts, ImpressionTid,
            OwnBlockingState, RequestedEntryFacts,
        };
        use auctioneer_provider::module_settings::{general::SettingsMap, resource_contracts};
        use auctioneer_provider::test_support::fake_general::FakeGeneral;
        use auctioneer_runtime::test_support::fake_clock_layouts;
        use serde_json::{Value, json, to_value};
        use std::collections::BTreeMap;
        use std::mem::{MaybeUninit, align_of, size_of};
        use std::ptr::NonNull;
        use std::time::Duration;

        const REQUIRED: &[&str] = &[
            "prepared_modules",
            "GeneralPlan",
            "GeneralExecution",
            "GeneralInstance",
            "FakeGeneral",
            "GeneralDisclosureEntry",
            "GeneralHostAnswer",
            "BidRequest",
            "BidderName",
            "ScopeEntry",
            "VecBidderName",
            "VecScopeEntry",
            "RequestedEntryFacts",
            "ScopedImpression",
            "ImpressionBacking",
            "ImpressionSlot",
            "ImpressionTid",
            "RefStr",
            "ImpressionFacts",
            "OwnedRoot",
            "OwnedImpression",
            "String",
            "RetainedBlocking",
            "Usize",
            "CandidateBackingSlot",
            "CandidateFacts",
            "Bool",
            "BlockingBacking",
            "RootReferences",
            "OwnBlockingState",
            "ScopedBid",
            "GeneralWarning",
            "ErrorEntry",
            "Value",
            "Imp",
            "IpNetwork",
            "VecUsize",
            "BidderResultBundle",
            "BTreeParent",
            "MaybeU16",
            "U16",
            "CandidateIdsMap",
            "HostSnapshotEntry",
            "GeneralRegistrationRef",
        ];

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum Failure {
            MissingLayout(&'static str),
            DuplicateLayout(&'static str),
            InvalidLayout(&'static str),
            Arithmetic,
            UnsupportedCorpus,
            QualificationUnavailable,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) struct NativeLeaf {
            pub name: &'static str,
            pub bytes: u64,
            pub alignment: u64,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) struct Formula {
            pub general_a: u64,
            pub general_b: u64,
            pub reuse: u64,
            pub diagnostic_context: u64,
            pub complete_general_context: u64,
            pub endpoints: EndpointTerms,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) struct EndpointTerms {
            pub authoring: u64,
            pub runtime: u64,
            pub module_sink: u64,
            pub per_recipient: u64,
            pub auction: u64,
            pub post_egress: u64,
            pub setup_validation: u64,
        }

        fn add<const N: usize>(values: [u64; N]) -> Result<u64, Failure> {
            values.into_iter().try_fold(0_u64, |sum, value| {
                sum.checked_add(value).ok_or(Failure::Arithmetic)
            })
        }

        fn times(count: u64, bytes: u64) -> Result<u64, Failure> {
            count.checked_mul(bytes).ok_or(Failure::Arithmetic)
        }

        fn length(value: &str) -> Result<u64, Failure> {
            u64::try_from(value.len()).map_err(|_error| Failure::Arithmetic)
        }

        struct Layouts<'facts> {
            rows: &'facts [NativeLeaf],
        }

        impl Layouts<'_> {
            fn validate(&self) -> Result<(), Failure> {
                for (index, row) in self.rows.iter().enumerate() {
                    if row.bytes == 0
                        || !row.alignment.is_power_of_two()
                        || !row.bytes.is_multiple_of(row.alignment)
                    {
                        return Err(Failure::InvalidLayout(row.name));
                    }
                    if self
                        .rows
                        .iter()
                        .take(index)
                        .any(|prior| prior.name == row.name)
                    {
                        return Err(Failure::DuplicateLayout(row.name));
                    }
                }
                for &name in REQUIRED {
                    self.leaf(name)?;
                }
                Ok(())
            }

            fn leaf(&self, name: &'static str) -> Result<NativeLeaf, Failure> {
                self.rows
                    .iter()
                    .find(|row| row.name == name)
                    .copied()
                    .ok_or(Failure::MissingLayout(name))
            }

            fn vector(&self, name: &'static str, count: u64) -> Result<u64, Failure> {
                times(count, self.leaf(name)?.bytes)
            }

            fn minimum(&self, name: &'static str) -> Result<u64, Failure> {
                Ok(match self.leaf(name)?.bytes {
                    1 => 8,
                    2..=1024 => 4,
                    _ => 1,
                })
            }

            fn collect(&self, name: &'static str, count: u64) -> Result<u64, Failure> {
                let minimum = self.minimum(name)?;
                let capacities = match count {
                    0 => 0,
                    1 => minimum,
                    2 => add([minimum, if minimum < 2 { 2 } else { 0 }])?,
                    _ => return Err(Failure::Arithmetic),
                };
                self.vector(name, capacities)
            }

            fn triangular(&self, name: &'static str, count: u64) -> Result<u64, Failure> {
                let successor = count.checked_add(1).ok_or(Failure::Arithmetic)?;
                let capacities = times(count, successor)?
                    .checked_div(2)
                    .ok_or(Failure::Arithmetic)?;
                self.vector(name, capacities)
            }

            fn amortized(&self, name: &'static str, count: u64) -> Result<u64, Failure> {
                if count == 0 {
                    return Ok(0);
                }
                let capacity = self.minimum(name)?.max(times(2, count)?);
                self.vector(name, times(2, capacity)?)
            }

            fn slots(fields: &[NativeLeaf]) -> Result<u64, Failure> {
                let alignment = fields
                    .iter()
                    .map(|field| field.alignment)
                    .max()
                    .ok_or(Failure::Arithmetic)?;
                let padding = alignment.checked_sub(1).ok_or(Failure::Arithmetic)?;
                fields.iter().try_fold(0_u64, |sum, field| {
                    let rounded = field
                        .bytes
                        .checked_add(padding)
                        .and_then(|bytes| bytes.checked_div(alignment))
                        .ok_or(Failure::Arithmetic)?;
                    add([sum, times(rounded, alignment)?])
                })
            }

            fn node(&self, key: &'static str, value: &'static str) -> Result<u64, Failure> {
                let mut keys = self.leaf(key)?;
                let mut values = self.leaf(value)?;
                keys.bytes = times(11, keys.bytes)?;
                values.bytes = times(11, values.bytes)?;
                Self::slots(&[
                    self.leaf("BTreeParent")?,
                    self.leaf("MaybeU16")?,
                    self.leaf("U16")?,
                    keys,
                    values,
                ])
            }
        }

        fn names() -> Result<u64, Failure> {
            add([length("fake_aaa")?, length("fake_alias")?])
        }

        fn view(model: &Layouts<'_>, domains: u64) -> Result<u64, Failure> {
            add([
                model.vector("ScopedImpression", 1)?,
                model.vector("ImpressionBacking", 1)?,
                model.vector("ImpressionSlot", 1)?,
                model.vector("ImpressionTid", 1)?,
                model.vector("RefStr", domains)?,
                model.vector("ImpressionFacts", 1)?,
            ])
        }

        fn capture_root(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.vector("RefStr", 2)?,
                arc_bound(model.leaf("OwnedRoot")?)?,
                model.vector("String", 2)?,
                names()?,
                capture_impressions(model)?,
            ])
        }

        fn capture_impressions(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([view(model, 0)?, model.vector("OwnedImpression", 1)?])
        }

        fn clones(model: &Layouts<'_>) -> Result<u64, Failure> {
            let strings = add([
                length("fake_module_auction")?,
                length("fake_imp")?,
                length("publisher.example")?,
                length("fake_account")?,
                length("fake_user")?,
            ])?;
            let original = add([
                model.vector("Imp", 1)?,
                strings,
                length("198.51.100.42")?,
                names()?,
                model.node("String", "Value")?,
            ])?;
            let prospective = add([
                original,
                model.node("String", "Value")?,
                length("badv")?,
                model.vector("Value", 2)?,
                names()?,
            ])?;
            add([original, times(3, prospective)?])
        }

        fn scope(model: &Layouts<'_>) -> Result<u64, Failure> {
            let header =
                Layouts::slots(&[model.leaf("VecBidderName")?, model.leaf("VecScopeEntry")?])?;
            add([
                model.vector("BidRequest", 1)?,
                header,
                model.vector("BidderName", 2)?,
                model.vector("ScopeEntry", 2)?,
                names()?,
                model.collect("RequestedEntryFacts", 2)?,
            ])
        }

        fn initialize(model: &Layouts<'_>, owners: u64) -> Result<u64, Failure> {
            add([
                model.vector("GeneralExecution", 1)?,
                model.vector("GeneralInstance", owners)?,
                model.vector("FakeGeneral", owners)?,
                times(2, model.vector("GeneralDisclosureEntry", owners)?)?,
                model.vector("GeneralHostAnswer", owners)?,
            ])
        }

        fn processed(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.vector("RequestedEntryFacts", 2)?,
                // Staged, accepted and caller-owned membership work masks.
                times(3, model.vector("Bool", 2)?)?,
                model.vector("Usize", 1)?,
                model.vector("Usize", 2)?,
                view(model, 2)?,
            ])
        }

        fn processed_retention(model: &Layouts<'_>) -> Result<u64, Failure> {
            // One included-index proposal and one retained snapshot-index list.
            let receiver = times(2, model.vector("Usize", 1)?)?;
            add([
                model.vector("Usize", 1)?,
                model.vector("RetainedBlocking", 2)?,
                capture_root(model)?,
                times(2, receiver)?,
            ])
        }

        fn receiver(model: &Layouts<'_>) -> Result<u64, Failure> {
            // Case B has no raw/aggregate reader, so it captures no blocking state.
            add([model.collect("Usize", 1)?, view(model, 1)?])
        }

        fn response(model: &Layouts<'_>, count: u64, receivers: u64) -> Result<u64, Failure> {
            let state = add([
                // Distinct roots are at most receivers; shared roots use less.
                arc_bound(model.leaf("RootReferences")?)?,
                model.vector("RefStr", 2)?,
                model.vector("ImpressionFacts", 1)?,
            ])?;
            add([
                model.vector("CandidateBackingSlot", count)?,
                model.vector("CandidateFacts", count)?,
                // Current outcome, transactional mask and Selection's work mask.
                times(3, model.vector("Bool", count)?)?,
                model.vector("Usize", count)?,
                model.vector("BlockingBacking", receivers)?,
                model.vector("OwnBlockingState", receivers)?,
                times(receivers, state)?,
            ])
        }

        fn final_view(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.vector("CandidateBackingSlot", 1)?,
                model.vector("CandidateFacts", 1)?,
                model.vector("Bool", 1)?,
            ])
        }

        fn warning_bytes(model: &Layouts<'_>, count: u64) -> Result<u64, Failure> {
            let messages = [
                "general host capability unavailable",
                "general required facts unavailable",
                "general callback failed",
                "general action discarded",
                "general work limit exceeded",
                "general policy rejected receiver",
                "General receiver stage unavailable",
                "general receiver processing unavailable",
                "general aggregate processing unavailable",
                "general final observation unavailable",
            ];
            let message = messages
                .into_iter()
                .map(str::len)
                .max()
                .ok_or(Failure::Arithmetic)?;
            let total = add([count, 2, 2, 1, 1])?;
            add([
                times(2, model.triangular("GeneralWarning", count)?)?,
                model.amortized("GeneralWarning", count)?,
                times(4, model.amortized("ErrorEntry", total)?)?,
                times(
                    total,
                    u64::try_from(message).map_err(|_error| Failure::Arithmetic)?,
                )?,
                model.node("BidderName", "BidderResultBundle")?,
                times(total, length("fake_alias")?)?,
                model.amortized("BidderName", 2)?,
                times(2, length("fake_alias")?)?,
            ])
        }

        fn shared(model: &Layouts<'_>) -> Result<u64, Failure> {
            let ids = add([
                model.node("BidderName", "VecUsize")?,
                names()?,
                times(2, model.vector("Usize", 1)?)?,
            ])?;
            add([
                model.vector("IpNetwork", 8)?,
                model.vector("IpNetwork", 11)?,
                model.vector("prepared_modules", 1)?,
                // The live cutover boxes the checked plan; its order buffers are separate.
                model.vector("GeneralPlan", 1)?,
                clones(model)?,
                scope(model)?,
                model.vector("Bool", 2)?,
                ids,
                final_view(model)?,
            ])
        }

        fn blocking_index(model: &Layouts<'_>) -> Result<u64, Failure> {
            Layouts::slots(&[model.leaf("Usize")?, model.leaf("Bool")?])
        }

        fn processed_blocking_growth(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.node("String", "Value")?,
                times(2, length("badv")?)?,
                model.collect("Value", 2)?,
                names()?,
                // BlockReceiverNames makes two calls, each with one proposed name.
                times(2, blocking_index(model)?)?,
            ])
        }

        pub(super) fn admit_mask_only_receiver(rows: &[NativeLeaf]) -> Result<(), Failure> {
            let model = Layouts { rows };
            model.validate()?;
            let available = add([processed(&model)?, processed_blocking_growth(&model)?])?;
            let required = times(2, receiver(&model)?)?;
            if available < required {
                return Err(Failure::UnsupportedCorpus);
            }
            Ok(())
        }

        fn case_a(model: &Layouts<'_>) -> Result<u64, Failure> {
            let settings = add([
                length("exclude")?,
                length("present_user_id")?,
                length("block_receiver_names")?,
                times(2, length("continue")?)?,
            ])?;
            add([
                shared(model)?,
                model.vector("GeneralRegistrationRef", 5)?,
                settings,
                model.vector("HostSnapshotEntry", 5)?,
                initialize(model, 2)?,
                times(2, processed(model)?)?,
                // Only the writer has a later blocking reader; its root is shared.
                processed_retention(model)?,
                model.vector("RetainedBlocking", 2)?,
                processed_blocking_growth(model)?,
                model.vector("CandidateIdsMap", 1)?,
                // The metadata-recovery control adds a second bid at one receiver:
                // raw stages cover two candidates, aggregate covers three.
                times(5, model.collect("ScopedBid", 2)?)?,
                model.vector("ScopedBid", 3)?,
                times(2, response(model, 2, 1)?)?,
                response(model, 3, 2)?,
                warning_bytes(model, 13)?,
            ])
        }

        fn case_b(model: &Layouts<'_>) -> Result<u64, Failure> {
            let grow = add([
                times(2, model.node("String", "Value")?)?,
                times(2, length("badv")?)?,
                times(2, model.collect("Value", 1)?)?,
                names()?,
                // Each of the two receiver visits proposes one name.
                times(2, blocking_index(model)?)?,
            ])?;
            add([
                shared(model)?,
                model.vector("GeneralRegistrationRef", 1)?,
                length("block_receiver_name")?,
                model.vector("HostSnapshotEntry", 1)?,
                initialize(model, 1)?,
                times(2, receiver(model)?)?,
                grow,
                model.collect("ScopedBid", 1)?,
                warning_bytes(model, 7)?,
            ])
        }

        fn endpoint_terms(model: &Layouts<'_>) -> Result<EndpointTerms, Failure> {
            let n = length(ENRICHMENT_ENDPOINT)?;
            let h = length("recipient.example.test")?;
            if n != 52 || h != 22 || length(ANALYTICS_ENDPOINT)? != n {
                return Err(Failure::UnsupportedCorpus);
            }
            let shared = model.vector("Usize", 3)?;
            let runtime = add([times(5, n)?, times(4, h)?, shared])?;
            let authoring = add([times(2, runtime)?, n])?;
            let module_sink = add([times(4, n)?, h])?;
            Ok(EndpointTerms {
                authoring,
                runtime,
                module_sink,
                per_recipient: add([times(20, n)?, times(13, h)?, times(3, shared)?])?,
                auction: add([times(2, authoring)?, runtime, module_sink])?,
                post_egress: add([runtime, module_sink])?,
                setup_validation: times(2, authoring)?,
            })
        }

        pub(super) fn measure(rows: &[NativeLeaf]) -> Result<Formula, Failure> {
            let model = Layouts { rows };
            model.validate()?;
            let general_a = case_a(&model)?;
            let general_b = case_b(&model)?;
            let reuse = general_a.max(general_b);
            let diagnostic_context = construction_diagnostic_costs(2).context_per_auction_bytes;
            Ok(Formula {
                general_a,
                general_b,
                reuse,
                diagnostic_context,
                complete_general_context: add([diagnostic_context, reuse])?,
                endpoints: endpoint_terms(&model)?,
            })
        }

        // Deliberately non-native arithmetic operands, never qualification facts.
        pub(super) fn arithmetic_leaves() -> Vec<NativeLeaf> {
            REQUIRED
                .iter()
                .copied()
                .map(|name| NativeLeaf {
                    name,
                    bytes: 1,
                    alignment: 1,
                })
                .collect()
        }

        fn native<T>(name: &'static str) -> Result<NativeLeaf, Failure> {
            Ok(NativeLeaf {
                name,
                bytes: u64::try_from(size_of::<T>()).map_err(|_error| Failure::Arithmetic)?,
                alignment: u64::try_from(align_of::<T>()).map_err(|_error| Failure::Arithmetic)?,
            })
        }

        pub(super) fn native_leaves(
            ip_network: Option<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            let ip = ip_network
                .filter(|leaf| leaf.name == "IpNetwork")
                .ok_or(Failure::MissingLayout("IpNetwork"))?;
            let mut rows = module_layouts::core()
                .into_iter()
                .chain(general_layouts())
                .map(|(name, bytes, alignment)| {
                    Ok(NativeLeaf {
                        name,
                        bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                        alignment: u64::try_from(alignment)
                            .map_err(|_error| Failure::Arithmetic)?,
                    })
                })
                .collect::<Result<Vec<_>, Failure>>()?;
            rows.extend([
                ip,
                native::<FakeGeneral<'static>>("FakeGeneral")?,
                native::<GeneralPlan>("GeneralPlan")?,
                native::<(&GeneralRegistration, Option<HostRestrictions>)>("GeneralHostAnswer")?,
                native::<BidRequest>("BidRequest")?,
                native::<BidderName>("BidderName")?,
                native::<(usize, usize)>("ScopeEntry")?,
                native::<Vec<BidderName>>("VecBidderName")?,
                native::<Vec<(usize, usize)>>("VecScopeEntry")?,
                native::<RequestedEntryFacts<'static>>("RequestedEntryFacts")?,
                native::<ImpressionTid<'static>>("ImpressionTid")?,
                native::<&str>("RefStr")?,
                native::<ImpressionFacts<'static>>("ImpressionFacts")?,
                native::<String>("String")?,
                native::<usize>("Usize")?,
                native::<CandidateFacts<'static>>("CandidateFacts")?,
                native::<bool>("Bool")?,
                native::<OwnBlockingState<'static>>("OwnBlockingState")?,
                native::<ErrorEntry>("ErrorEntry")?,
                native::<Value>("Value")?,
                native::<Imp>("Imp")?,
                native::<Vec<usize>>("VecUsize")?,
                native::<BidderResultBundle>("BidderResultBundle")?,
                native::<Option<NonNull<()>>>("BTreeParent")?,
                native::<MaybeUninit<u16>>("MaybeU16")?,
                native::<u16>("U16")?,
                native::<BTreeMap<BidderName, Vec<usize>>>("CandidateIdsMap")?,
                native::<&GeneralRegistration>("GeneralRegistrationRef")?,
                native::<(Component<'static>, Option<HostRestrictions>)>("HostSnapshotEntry")?,
            ]);
            Layouts { rows: &rows }.validate()?;
            Ok(rows)
        }

        // Supersedes the older corpus-extension draft. Insert inside finite_fixture.
        // All authoring models use public concrete constructors. No deserialize scratch
        // is hidden in setup. The frozen three controls and Corpus::new are unchanged.

        pub(super) struct GeneralCorpus {
            base: Corpus,
            policy: ModulePolicy,
            recipients: bool,
        }

        fn canonical_policy_literal(case: Case, recipients: bool) -> Result<Value, Failure> {
            let mut document = policy_literal(case)?;
            let stages = document
                .get_mut("general")
                .and_then(Value::as_object_mut)
                .ok_or(Failure::UnsupportedCorpus)?;
            for key in [
                "processed_auction_request",
                "bidder_request",
                "raw_bidder_response",
                "all_processed_bid_responses",
                "auction_response",
            ] {
                stages
                    .entry(key.to_owned())
                    .or_insert_with(|| Value::Array(Vec::new()));
            }
            if !recipients {
                let fields = document.as_object_mut().ok_or(Failure::UnsupportedCorpus)?;
                for key in [
                    "enrichment",
                    "analytics",
                    "enrichment_settings",
                    "analytics_settings",
                    "analytics_timing",
                ] {
                    fields.remove(key).ok_or(Failure::UnsupportedCorpus)?;
                }
                fields.insert("enrichment".into(), Value::Array(Vec::new()));
                fields.insert("analytics".into(), Value::Array(Vec::new()));
            }
            Ok(document)
        }

        pub(super) fn direct_request() -> BidRequest {
            use auctioneer_openrtb::ext::imp::{ExtImpPrebid, ImpExt};
            use auctioneer_openrtb::types::bid_request::Banner;
            use auctioneer_openrtb::types::device::Device;
            use auctioneer_openrtb::types::field::JsonField;
            use auctioneer_openrtb::types::inventory::{Publisher, Site};
            use auctioneer_openrtb::types::regs::Regs;
            use auctioneer_openrtb::types::user::User;
            BidRequest {
                id: "fake_module_auction".to_owned(),
                imp: vec![Imp {
                    id: "fake_imp".to_owned(),
                    banner: Some(Banner {
                        w: Some(300),
                        h: Some(250),
                        ..Banner::default()
                    }),
                    ext: Some(ImpExt {
                        prebid: JsonField::Value(ExtImpPrebid {
                            bidder: BTreeMap::from([
                                ("fake_aaa".to_owned(), Value::Object(Default::default())),
                                ("fake_alias".to_owned(), Value::Object(Default::default())),
                            ]),
                            ..ExtImpPrebid::default()
                        }),
                        ..ImpExt::default()
                    }),
                    ..Imp::default()
                }],
                site: Some(Site {
                    domain: Some("publisher.example".to_owned()),
                    publisher: Some(Publisher {
                        id: Some("fake_account".to_owned()),
                        ..Publisher::default()
                    }),
                    ..Site::default()
                }),
                user: Some(User {
                    id: Some("fake_user".to_owned()),
                    ..User::default()
                }),
                device: Some(Device {
                    ip: Some("198.51.100.42".to_owned()),
                    ..Device::default()
                }),
                regs: Some(Regs {
                    gdpr: Some(0),
                    ..Regs::default()
                }),
                ..BidRequest::default()
            }
        }

        fn direct_stages(case: Case) -> GeneralStages {
            match case {
                Case::Receiver => GeneralStages {
                    bidder_request: vec!["fake_general_receiver_writer".to_owned()],
                    ..GeneralStages::default()
                },
                Case::MaskOnlyReceiver => GeneralStages {
                    processed_auction_request: vec!["fake_general_reader".to_owned()],
                    bidder_request: vec!["fake_general_writer".to_owned()],
                    ..GeneralStages::default()
                },
                Case::Processed { writer_first, .. } => {
                    let order = if writer_first {
                        ["fake_general_writer", "fake_general_reader"]
                    } else {
                        ["fake_general_reader", "fake_general_writer"]
                    };
                    GeneralStages {
                        processed_auction_request: order.map(str::to_owned).into(),
                        raw_bidder_response: vec!["fake_general_writer".to_owned()],
                        all_processed_bid_responses: vec!["fake_general_writer".to_owned()],
                        auction_response: vec!["fake_general_writer".to_owned()],
                        ..GeneralStages::default()
                    }
                }
            }
        }

        fn direct_general_settings(case: Case) -> Result<SettingsMap, Failure> {
            use auctioneer_provider::module_settings::general::{
                fake_general_reader as reader, fake_general_receiver_writer as receiver,
                fake_general_writer as writer,
            };
            Ok(match case {
                Case::MaskOnlyReceiver => direct_mask_only_settings(),
                Case::Receiver => SettingsMap {
                    fake_general_receiver_writer: Some(receiver::Entry {
                        settings: receiver::Settings {
                            forbid_factory: Some(false),
                            receiver_action: Some("block_receiver_name".to_owned()),
                            ..receiver::Settings::default()
                        },
                    }),
                    ..SettingsMap::default()
                },
                Case::Processed {
                    raw,
                    aggregate,
                    final_selected,
                    ..
                } => {
                    if !matches!(final_selected, 1 | 2) {
                        return Err(Failure::UnsupportedCorpus);
                    }
                    SettingsMap {
                        fake_general_reader: Some(reader::Entry {
                            settings: reader::Settings {
                                forbid_factory: Some(false),
                                processed_action: Some("exclude".to_owned()),
                                processed_when: Some("present_user_id".to_owned()),
                                processed_index: Some(0),
                                ..reader::Settings::default()
                            },
                        }),
                        fake_general_writer: Some(writer::Entry {
                            settings: writer::Settings {
                                forbid_factory: Some(false),
                                processed_action: Some("block_receiver_names".to_owned()),
                                raw_action: Some(raw.literal().to_owned()),
                                raw_index: (raw == Action::Exclude).then_some(0),
                                aggregate_action: Some(aggregate.literal().to_owned()),
                                aggregate_index: (aggregate == Action::Exclude).then_some(0),
                                final_selected: Some(i64::from(final_selected)),
                                ..writer::Settings::default()
                            },
                        }),
                        ..SettingsMap::default()
                    }
                }
            })
        }

        fn direct_mask_only_settings() -> SettingsMap {
            use auctioneer_provider::module_settings::general::{
                fake_general_reader as reader, fake_general_writer as writer,
            };
            SettingsMap {
                fake_general_reader: Some(reader::Entry {
                    settings: reader::Settings {
                        forbid_factory: Some(false),
                        processed_action: Some("continue".to_owned()),
                        ..reader::Settings::default()
                    },
                }),
                fake_general_writer: Some(writer::Entry {
                    settings: writer::Settings {
                        forbid_factory: Some(false),
                        receiver_action: Some("reject".to_owned()),
                        receiver_when: Some("first_original_receiver".to_owned()),
                        ..writer::Settings::default()
                    },
                }),
                ..SettingsMap::default()
            }
        }

        fn direct_policy(case: Case, recipients: bool) -> Result<ModulePolicy, Failure> {
            use auctioneer_config::modules::{ModuleAnalyticsTiming, ModuleRequestTiming};
            use auctioneer_provider::module_settings::{analytics as a, enrichment as e};
            let mut policy = ModulePolicy {
                general: direct_stages(case),
                general_settings: Some(direct_general_settings(case)?),
                request_timing: Some(ModuleRequestTiming {
                    minimum_bidder_window_ms: 17,
                    construction_allowance_ms: 29,
                }),
                ..ModulePolicy::default()
            };
            if recipients {
                policy.enrichment = vec!["fake_enrichment_recipient".to_owned()];
                policy.analytics = vec!["fake_analytics_recipient".to_owned()];
                policy.analytics_timing = Some(ModuleAnalyticsTiming {
                    total_lifetime_ms: 31,
                });
                policy.enrichment_settings = Some(e::SettingsMap {
                    fake_enrichment_recipient: Some(e::fake_enrichment_recipient::Entry {
                        settings: e::fake_enrichment_recipient::Settings {
                            endpoint: Some(ENRICHMENT_ENDPOINT.to_owned()),
                            forbid_construction: Some(false),
                        },
                    }),
                });
                policy.analytics_settings = Some(a::SettingsMap {
                    fake_analytics_recipient: Some(a::fake_analytics_recipient::Entry {
                        settings: a::fake_analytics_recipient::Settings {
                            endpoint: Some(ANALYTICS_ENDPOINT.to_owned()),
                            forbid_construction: Some(false),
                        },
                    }),
                    ..a::SettingsMap::default()
                });
            }
            Ok(policy)
        }

        pub(super) fn direct_config(policy: ModulePolicy) -> AuctioneerAppConfig {
            use auctioneer_config::policy::HostPolicy;
            AuctioneerAppConfig {
                host: HostPolicy {
                    aliases: Some(BTreeMap::from([(
                        "fake_alias".to_owned(),
                        "fake_aaa".to_owned(),
                    )])),
                    ..HostPolicy::default()
                },
                modules: Some(Box::new(policy)),
                ..AuctioneerAppConfig::default()
            }
        }

        impl GeneralCorpus {
            pub(super) fn new(case: Case) -> Result<Self, Failure> {
                Self::selected(case, false)
            }

            pub(super) fn with_recipients(case: Case) -> Result<Self, Failure> {
                Self::selected(case, true)
            }

            fn selected(case: Case, recipients: bool) -> Result<Self, Failure> {
                if case == Case::MaskOnlyReceiver && recipients {
                    return Err(Failure::UnsupportedCorpus);
                }
                Ok(Self {
                    base: Corpus {
                        case,
                        request: direct_request(),
                        policy: direct_policy(case, true)?,
                        headers: RequestHeaders::default(),
                        aliases: json!({"fake_alias": "fake_aaa"}),
                        mode: HostMode::FixedReadyUnrestricted,
                    },
                    policy: direct_policy(case, recipients)?,
                    recipients,
                })
            }

            pub(super) fn admit(&self) -> Result<(), Failure> {
                if self.base.case == Case::MaskOnlyReceiver && self.recipients {
                    return Err(Failure::UnsupportedCorpus);
                }
                let supported_host = match self.base.mode {
                    HostMode::FixedReadyUnrestricted => true,
                    HostMode::ConstructionAdvance { .. } => {
                        self.base.case != Case::MaskOnlyReceiver && self.recipients
                    }
                    HostMode::Unsupported => false,
                };
                let headers = [
                    &self.base.headers.referer,
                    &self.base.headers.user_agent,
                    &self.base.headers.dnt,
                    &self.base.headers.sec_gpc,
                    &self.base.headers.true_client_ip,
                    &self.base.headers.x_forwarded_for,
                    &self.base.headers.x_real_ip,
                    &self.base.headers.remote_addr,
                    &self.base.headers.content_encoding,
                ];
                if !supported_host
                    || headers.iter().any(|field| field.is_some())
                    || !self.base.request.other.is_empty()
                    || self.base.aliases != json!({"fake_alias": "fake_aaa"})
                    || to_value(&self.base.request).map_err(|_error| Failure::UnsupportedCorpus)?
                        != request_literal()
                    || to_value(&self.base.policy).map_err(|_error| Failure::UnsupportedCorpus)?
                        != canonical_policy_literal(self.base.case, true)?
                    || to_value(&self.policy).map_err(|_error| Failure::UnsupportedCorpus)?
                        != canonical_policy_literal(self.base.case, self.recipients)?
                {
                    return Err(Failure::UnsupportedCorpus);
                }
                Ok(())
            }

            pub(super) const fn policy(&self) -> &ModulePolicy {
                &self.policy
            }

            pub(super) const fn case(&self) -> Case {
                self.base.case
            }

            pub(super) const fn host_mode(&self) -> HostMode {
                self.base.mode
            }

            pub(super) fn with_mode(mut self, mode: HostMode) -> Self {
                self.base.mode = mode;
                self
            }

            pub(super) fn with_drift(mut self, drift: Drift) -> Result<Self, Failure> {
                match drift {
                    Drift::Request => self.base.request.id.push_str("_changed"),
                    Drift::Header => self.base.headers.sec_gpc = Some("1"),
                    Drift::Alias => self.base.aliases["fake_alias"] = json!("fake_bbb"),
                    Drift::Flatten => {
                        self.base
                            .request
                            .other
                            .insert("id".into(), json!("fake_module_auction"));
                    }
                    Drift::Policy => {
                        self.policy.general.auction_response =
                            vec!["fake_general_reader".to_owned()];
                    }
                    Drift::Endpoint => {
                        let settings = self
                            .policy
                            .analytics_settings
                            .as_mut()
                            .and_then(|map| map.fake_analytics_recipient.as_mut())
                            .ok_or(Failure::UnsupportedCorpus)?;
                        settings.settings.endpoint =
                            Some("https://other.example.test/report".to_owned());
                    }
                }
                Ok(self)
            }

            pub(super) fn into_parts(self) -> (BidRequest, ModulePolicy) {
                (self.base.request, self.policy)
            }
        }

        // Complete auction/post arithmetic for the same one-E/one-A closed corpus.
        // No qualifier, guessed leaf, new budget, target, default or physical claim.

        pub(super) struct CompleteFormula {
            pub context: u64,
            pub post_egress: u64,
        }

        fn recipient_leaves(rows: &[NativeLeaf]) -> Result<(), Failure> {
            let model = Layouts { rows };
            model.validate()?;
            for name in [
                "EnrichmentRegistrationRef",
                "AnalyticsRegistrationRef",
                "OptionHostRestrictions",
                "EnrichmentWarning",
                "FakeEnrichmentSettingsView",
                "FakeEnrichmentProgram",
                "FakeAnalyticsSettingsView",
                "FakeAnalyticsProgram",
                "OutboundBuildError",
                "AcceptedRequest",
                "PendingFinalizedModuleCall",
                "BidderHttpRequest",
                "BidderCall",
                "BidderCallResult",
                "ReadyCallResults",
                "AnalyticsReceiverRecord",
                "RefBidderName",
                "AnalyticsRecipientGrant",
                "AnalyticsProjection",
                "analytics_recipient",
                "analytics_start_closure_boxed",
                "analytics_run_future_boxed",
                "analytics_expired_future_boxed",
            ] {
                model.leaf(name)?;
            }
            Ok(())
        }

        pub(super) fn complete_native_leaves(
            ip_network: Option<NativeLeaf>,
            enrichment_warning: Option<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            use auctioneer_exchange::run::AnalyticsProjection;
            use auctioneer_exchange::{BidderCall, BidderCallResult, FanoutInternalError};
            use auctioneer_privacy::HostRestrictions;
            use auctioneer_privacy::module_decision::RecipientGrants;
            use auctioneer_provider::analytics::AnalyticsRegistration;
            use auctioneer_provider::enrichment::EnrichmentRegistration;
            use auctioneer_provider::test_support::fake_analytics::{
                FakeAnalyticsProgram, FakeAnalyticsSettingsView,
            };
            use auctioneer_provider::test_support::fake_enrichment::{
                FakeEnrichmentProgram, FakeEnrichmentSettingsView,
            };
            use auctioneer_provider::{
                AcceptedRequest, BidderHttpRequest, CallReservation, OutboundBuildError,
            };
            use std::future::Ready;
            let warning = enrichment_warning
                .filter(|row| row.name == "EnrichmentWarning")
                .ok_or(Failure::MissingLayout("EnrichmentWarning"))?;
            let mut rows = native_leaves(ip_network)?;
            for (name, bytes, alignment) in super::native_script::layouts() {
                rows.push(NativeLeaf {
                    name,
                    bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                    alignment: u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?,
                });
            }
            for (name, bytes, alignment) in module_layouts::analytics_futures() {
                rows.push(NativeLeaf {
                    name,
                    bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                    alignment: u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?,
                });
            }
            rows.extend([
                warning,
                native::<&EnrichmentRegistration>("EnrichmentRegistrationRef")?,
                native::<&AnalyticsRegistration>("AnalyticsRegistrationRef")?,
                native::<Option<HostRestrictions>>("OptionHostRestrictions")?,
                native::<FakeEnrichmentSettingsView<'static>>("FakeEnrichmentSettingsView")?,
                native::<FakeEnrichmentProgram>("FakeEnrichmentProgram")?,
                native::<FakeAnalyticsSettingsView<'static>>("FakeAnalyticsSettingsView")?,
                native::<FakeAnalyticsProgram>("FakeAnalyticsProgram")?,
                native::<OutboundBuildError>("OutboundBuildError")?,
                native::<AcceptedRequest<'static>>("AcceptedRequest")?,
                native::<(BidderCall, CallReservation<'static>)>("PendingFinalizedModuleCall")?,
                native::<BidderHttpRequest>("BidderHttpRequest")?,
                native::<BidderCall>("BidderCall")?,
                native::<BidderCallResult>("BidderCallResult")?,
                native::<Ready<Result<Vec<BidderCallResult>, FanoutInternalError>>>(
                    "ReadyCallResults",
                )?,
                native::<(BidderName, bool, bool, bool)>("AnalyticsReceiverRecord")?,
                native::<&BidderName>("RefBidderName")?,
                native::<(&AnalyticsRegistration, RecipientGrants)>("AnalyticsRecipientGrant")?,
                native::<AnalyticsProjection>("AnalyticsProjection")?,
            ]);
            let model = Layouts { rows: &rows };
            let ready = model.leaf("ReadyCallResults")?;
            let script = model.leaf("native_script_bidder_send_boxed")?;
            let alignment = ready.alignment.max(script.alignment);
            let bytes = ready
                .bytes
                .max(script.bytes)
                .checked_next_multiple_of(alignment)
                .ok_or(Failure::Arithmetic)?;
            rows.push(NativeLeaf {
                name: "AuctionFanoutFutureBound",
                bytes,
                alignment,
            });
            recipient_leaves(&rows)?;
            Ok(rows)
        }

        fn common_wire(inputs: &AuctionResourceInputs) -> Result<u64, Failure> {
            use auctioneer_runtime::budget::{
                ASSEMBLY_FACTOR, HEADER_MAP_CHARGE, OUTBOUND_FINALIZE_FIXED_BYTES,
                OUTBOUND_HEADER_MAP_CHARGE, RESPONSE_ASSEMBLY_FACTOR,
                derive_isolate_budget_with_baked_config,
            };
            let limits = &inputs.limits;
            let derived = derive_isolate_budget_with_baked_config(
                limits,
                &inputs.target,
                inputs.outbound_meta_bytes,
                inputs.construction_costs,
                inputs.product_default_bytes,
                inputs.catalog_costs,
            )
            .map_err(|_error| Failure::UnsupportedCorpus)?;
            add([
                limits.max_outbound_raw_bytes,
                limits.max_outbound_request_bytes,
                u64::from(inputs.outbound_meta_bytes),
                OUTBOUND_HEADER_MAP_CHARGE,
                limits.max_decoded_bytes,
                HEADER_MAP_CHARGE,
                times(limits.max_decoded_bytes, limits.response_parse_factor)?,
                times(
                    u64::from(limits.max_parsed_nodes),
                    limits.response_node_peak_bytes,
                )?,
                times(
                    limits.max_decoded_bytes,
                    add([RESPONSE_ASSEMBLY_FACTOR, ASSEMBLY_FACTOR])?,
                )?,
                OUTBOUND_FINALIZE_FIXED_BYTES,
                derived.per_stream_peak,
            ])
        }

        fn wire_owner(
            model: &Layouts<'_>,
            view: &'static str,
            program: &'static str,
        ) -> Result<u64, Failure> {
            // Actual private fake has exactly these two fields. Maximum-aligned slots
            // bound its pointee for any field order; neither Send program owns payload.
            let fake_box = Layouts::slots(&[model.leaf(view)?, model.leaf(program)?])?;
            let errors = u64::try_from(auctioneer_provider::MAX_RETAINED_SINK_ERRORS)
                .map_err(|_error| Failure::Arithmetic)?;
            add([
                fake_box,
                model.vector("OutboundBuildError", errors)?,
                model.collect("AcceptedRequest", 1)?,
                model.collect("PendingFinalizedModuleCall", 1)?,
                model.collect("BidderHttpRequest", 1)?,
                model.vector("BidderCall", 1)?,
                model.vector("BidderCallResult", 1)?,
                model.vector("native_script_module_send_boxed", 1)?,
            ])
        }

        fn prospective_clone(model: &Layouts<'_>) -> Result<u64, Failure> {
            let strings = add([
                length("fake_module_auction")?,
                length("fake_imp")?,
                length("publisher.example")?,
                length("fake_account")?,
                length("fake_user")?,
            ])?;
            add([
                model.vector("Imp", 1)?,
                strings,
                length("198.51.100.42")?,
                names()?,
                times(2, model.node("String", "Value")?)?,
                length("badv")?,
                model.vector("Value", 2)?,
                names()?,
            ])
        }

        pub(super) fn enrichment_warning_storage(rows: &[NativeLeaf]) -> Result<u64, Failure> {
            let model = Layouts { rows };
            // An invoked owner can lose both its stage and the bidder window:
            // retain its controller warning and both distinct terminal warnings.
            // Charge every existing warning destination for all three entries.
            add([
                times(4, model.amortized("ErrorEntry", 3)?)?,
                length("enrichment module contribution discarded")?,
                length("enrichment stage unavailable")?,
                length("enrichment bidder window unavailable")?,
            ])
        }

        fn enrichment_auction(
            model: &Layouts<'_>,
            wire: u64,
            endpoints: EndpointTerms,
        ) -> Result<u64, Failure> {
            let context_growth = add([
                times(2, model.node("String", "Value")?)?,
                length("content")?,
                length("context")?,
            ])?;
            let warning_growth = enrichment_warning_storage(model.rows)?;
            add([
                length(ENRICHMENT_ENDPOINT)?,
                model.collect("EnrichmentRegistrationRef", 1)?,
                model.vector("HostSnapshotEntry", 1)?,
                model.vector("OptionHostRestrictions", 1)?,
                model.vector("EnrichmentWarning", 1)?,
                warning_growth,
                wire,
                endpoints.per_recipient,
                prospective_clone(model)?,
                times(3, context_growth)?,
            ])
        }

        fn analytics_auction(
            model: &Layouts<'_>,
            endpoints: EndpointTerms,
        ) -> Result<u64, Failure> {
            // Actual private receiver fact: &BidderName plus attempted/success/failed.
            let receiver_fact = Layouts::slots(&[
                model.leaf("RefBidderName")?,
                model.leaf("Bool")?,
                model.leaf("Bool")?,
                model.leaf("Bool")?,
            ])?;
            add([
                length(ANALYTICS_ENDPOINT)?,
                model.collect("AnalyticsRegistrationRef", 1)?,
                model.vector("HostSnapshotEntry", 1)?,
                model.vector("AnalyticsReceiverRecord", 2)?,
                names()?,
                times(2, receiver_fact)?,
                model.vector("AnalyticsProjection", 1)?,
                times(2, model.vector("AnalyticsRecipientGrant", 1)?)?,
                model.collect("analytics_recipient", 1)?,
                length(ANALYTICS_ENDPOINT)?,
                endpoints.authoring,
            ])
        }

        pub(super) fn measure_complete(
            rows: &[NativeLeaf],
            inputs: &AuctionResourceInputs,
        ) -> Result<CompleteFormula, Failure> {
            recipient_leaves(rows)?;
            let model = Layouts { rows };
            let general = measure(rows)?;
            let shared_wire = common_wire(inputs)?;
            let wire_enrichment = add([
                shared_wire,
                wire_owner(
                    &model,
                    "FakeEnrichmentSettingsView",
                    "FakeEnrichmentProgram",
                )?,
            ])?;
            let wire_analytics = add([
                shared_wire,
                wire_owner(&model, "FakeAnalyticsSettingsView", "FakeAnalyticsProgram")?,
            ])?;
            let enrichment_auction =
                enrichment_auction(&model, wire_enrichment, general.endpoints)?;
            let analytics_auction = analytics_auction(&model, general.endpoints)?;
            // One bidder fanout future, conservatively covering either closed
            // host. Module futures are separately charged at their concrete size.
            let additions = add([
                enrichment_auction,
                analytics_auction,
                model.vector("AuctionFanoutFutureBound", 1)?,
            ])?;
            let auction_a = add([general.diagnostic_context, general.general_a, additions])?;
            let auction_b = add([general.diagnostic_context, general.general_b, additions])?;
            let post_egress = add([
                length(ANALYTICS_ENDPOINT)?,
                times(2, model.vector("AnalyticsRecipientGrant", 1)?)?,
                model.collect("analytics_recipient", 1)?,
                model.vector("analytics_start_closure_boxed", 1)?,
                model.vector("analytics_run_future_boxed", 1)?,
                model.vector("analytics_expired_future_boxed", 1)?,
                wire_analytics,
                general.endpoints.post_egress,
            ])?;
            Ok(CompleteFormula {
                context: auction_a.max(auction_b),
                post_egress,
            })
        }

        // Source-keyed setup sum, not another reserve or a measured-fit coefficient.
        // Per-case initialization is sequential; resident cold owners remain separate.

        pub(super) struct SetupFormula {
            pub initialization: u64,
            pub cold_registry: u64,
            pub executor_notify: u64,
        }

        fn arc_bound(payload: NativeLeaf) -> Result<u64, Failure> {
            use std::alloc::Layout;
            use std::sync::atomic::AtomicUsize;
            let layout = Layout::from_size_align(
                usize::try_from(payload.bytes).map_err(|_error| Failure::Arithmetic)?,
                usize::try_from(payload.alignment).map_err(|_error| Failure::Arithmetic)?,
            )
            .map_err(|_error| Failure::Arithmetic)?;
            // Pinned alloc/sync.rs ArcInner: repr(C) strong/weak atomics, then T.
            let (allocation, _) = Layout::new::<[AtomicUsize; 2]>()
                .extend(layout)
                .map_err(|_error| Failure::Arithmetic)?;
            u64::try_from(allocation.pad_to_align().size()).map_err(|_error| Failure::Arithmetic)
        }

        fn slot_leaf(name: &'static str, fields: &[NativeLeaf]) -> Result<NativeLeaf, Failure> {
            Ok(NativeLeaf {
                name,
                bytes: Layouts::slots(fields)?,
                alignment: fields
                    .iter()
                    .map(|field| field.alignment)
                    .max()
                    .ok_or(Failure::Arithmetic)?,
            })
        }

        fn dom(model: &Layouts<'_>, value: &Value) -> Result<u64, Failure> {
            match value {
                Value::String(text) => length(text),
                Value::Array(items) => items.iter().try_fold(
                    model.vector(
                        "Value",
                        u64::try_from(items.len()).map_err(|_error| Failure::Arithmetic)?,
                    )?,
                    |sum, item| add([sum, dom(model, item)?]),
                ),
                Value::Object(fields) => {
                    // Every enumerated frozen DOM map fits pinned std's eleven-key
                    // leaf. Refuse a changed shape instead of inventing a node factor.
                    if fields.len() > 11 {
                        return Err(Failure::UnsupportedCorpus);
                    }
                    let header = if fields.is_empty() {
                        0
                    } else {
                        model.node("String", "Value")?
                    };
                    fields.iter().try_fold(header, |sum, (key, item)| {
                        add([sum, length(key)?, dom(model, item)?])
                    })
                }
                Value::Null | Value::Bool(_) | Value::Number(_) => Ok(0),
            }
        }

        fn direct_request_heap(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.vector("Imp", 1)?,
                length("fake_module_auction")?,
                length("fake_imp")?,
                length("publisher.example")?,
                length("fake_account")?,
                length("fake_user")?,
                length("198.51.100.42")?,
                names()?,
                model.node("String", "Value")?,
                // BTreeMap::from(array) first collects/sorts its initialized pairs.
                model.vector("StringValuePair", 2)?,
            ])
        }

        fn direct_policy_heap(
            model: &Layouts<'_>,
            case: Case,
            recipients: bool,
        ) -> Result<u64, Failure> {
            let general = match case {
                // The reviewed smaller row reuses A's larger source-constructor
                // population; it does not create another charge or allowance.
                Case::MaskOnlyReceiver => {
                    return direct_policy_heap(
                        model,
                        Case::Processed {
                            writer_first: false,
                            raw: Action::Continue,
                            aggregate: Action::Continue,
                            final_selected: 1,
                        },
                        recipients,
                    );
                }
                Case::Receiver => add([
                    model.vector("String", 1)?,
                    length("fake_general_receiver_writer")?,
                    length("block_receiver_name")?,
                ])?,
                Case::Processed { raw, aggregate, .. } => add([
                    model.vector("String", 5)?,
                    length("fake_general_reader")?,
                    times(4, length("fake_general_writer")?)?,
                    length("exclude")?,
                    length("present_user_id")?,
                    length("block_receiver_names")?,
                    length(raw.literal())?,
                    length(aggregate.literal())?,
                ])?,
            };
            if !recipients {
                return Ok(general);
            }
            add([
                general,
                model.vector("String", 2)?,
                length("fake_enrichment_recipient")?,
                length("fake_analytics_recipient")?,
                length(ENRICHMENT_ENDPOINT)?,
                length(ANALYTICS_ENDPOINT)?,
            ])
        }

        fn config_wrapper(model: &Layouts<'_>) -> Result<u64, Failure> {
            add([
                model.vector("ModulePolicy", 1)?,
                model.node("String", "String")?,
                names()?,
                model.vector("StringStringPair", 1)?,
            ])
        }

        fn registry_entries(model: &Layouts<'_>) -> Result<u64, Failure> {
            // RegistryEntry's three actual fields, not a mirror repr(Rust) definition.
            let entry = slot_leaf(
                "RegistryEntryBound",
                &[
                    model.leaf("RefBidderInfo")?,
                    model.leaf("OptionStr")?,
                    model.leaf("BoxDynBidder")?,
                ],
            )?;
            let mut fields = [
                model.leaf("BTreeParent")?,
                model.leaf("MaybeU16")?,
                model.leaf("U16")?,
                model.leaf("BidderName")?,
                entry,
            ];
            fields[3].bytes = times(11, fields[3].bytes)?;
            fields[4].bytes = times(11, fields[4].bytes)?;
            Layouts::slots(&fields)
        }

        fn registry_setup(model: &Layouts<'_>) -> Result<u64, Failure> {
            let keys = add([length("fake_aaa")?, length("fake_bbb")?, length("fake_pp")?])?;
            add([
                registry_entries(model)?,
                model.vector("BidderInfo", 3)?,
                model.vector("FakeBidder", 3)?,
                model.vector("MediaType", 3)?,
                times(2, keys)?,
                times(3, length("https://bidder.example/auction")?)?,
                length("fam_a")?,
                length("fam_b")?,
                length("fam_c")?,
                times(
                    3,
                    add([
                        length("https://sync.bidder.example/sync?back={{.RedirectURL}}")?,
                        length("$UID")?,
                    ])?,
                )?,
            ])
        }

        pub(super) fn construction_registry_bytes(rows: &[NativeLeaf]) -> Result<u64, Failure> {
            let model = Layouts { rows };
            model.validate()?;
            add([
                registry_entries(&model)?,
                length("fake_aaa")?,
                length("fake_bbb")?,
                length("fake_pp")?,
                model.vector("ConstructionBidder", 3)?,
            ])
        }

        pub(super) fn construction_advance(policy: &ModulePolicy) -> Result<Duration, Failure> {
            let timing = policy.request_timing.ok_or(Failure::UnsupportedCorpus)?;
            Duration::from_millis(timing.construction_allowance_ms)
                .checked_add(Duration::from_millis(timing.minimum_bidder_window_ms))
                .ok_or(Failure::Arithmetic)
        }

        pub(super) fn construction_native_leaves(
            mut rows: Vec<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            let (name, bytes, alignment) = super::finite_recipients::construction_layout();
            rows.push(NativeLeaf {
                name,
                bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                alignment: u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?,
            });
            Layouts { rows: &rows }.validate()?;
            Ok(rows)
        }

        fn executor_notify(model: &Layouts<'_>) -> Result<u64, Failure> {
            // futures-executor 0.3.34 ThreadNotify has Thread and AtomicBool fields.
            // The calling libtest thread is the existing host-owned thread; cloning
            // its Thread handle does not construct another Thread owner or OS thread.
            let notify = slot_leaf(
                "ThreadNotifyBound",
                &[model.leaf("Thread")?, model.leaf("AtomicBool")?],
            )?;
            arc_bound(notify)
        }

        fn serde_bytes(value: &Value) -> Result<u64, Failure> {
            let bytes = auctioneer_runtime::serialized_json_bytes(value)
                .map_err(|_error| Failure::Arithmetic)?;
            // serde_json::to_vec starts with capacity 128, then the pinned Vec growth
            // recurrence. This is the constructor's source constant, not an allowance.
            times(2, 128_u64.max(times(2, bytes)?))
        }

        fn reply_literals(case: Case) -> [Value; 4] {
            let (attempted, bids) = match case {
                Case::Receiver => (2_u32, true),
                Case::MaskOnlyReceiver => (1_u32, true),
                Case::Processed { raw, aggregate, .. } => (
                    1_u32,
                    raw != Action::Exclude && aggregate != Action::Exclude,
                ),
            };
            [
                json!({"id": "fake_module_auction", "cur": "USD", "seatbid": [{"seat": "fake_upstream", "bid": [
                    {"id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64, "adm": "fake_creative",
                     "crid": "fake_creative_id", "w": 300_u32, "h": 250_u32, "mtype": 1_u8,
                     "cat": null, "attr": "fake_wrong_type"},
                    {"id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64, "adm": "fake_creative",
                     "crid": "fake_creative_id", "w": 300_u32, "h": 250_u32, "mtype": 1_u8}
                ]}]}),
                json!({"id": "1"}),
                json!({"id": "delivered"}),
                json!({"outcome": if bids { "bids" } else { "no_bid" }, "admitted": 2_u32,
                    "attempted": attempted, "successful": attempted, "failed": 0_u32,
                    "elapsed": {"secs": 0_u64, "nanos": 0_u32}}),
            ]
        }

        fn guard_cost(
            model: &Layouts<'_>,
            case: Case,
            request: &Value,
            full: &Value,
        ) -> Result<u64, Failure> {
            let empty = Value::Null;
            let writer = if let Case::Processed { .. } = case {
                full.get("general_settings")
                    .and_then(|value| value.get("fake_general_writer"))
                    .and_then(|value| value.get("settings"))
                    .ok_or(Failure::UnsupportedCorpus)?
            } else {
                &empty
            };
            // policy_literal first owns the writer Value, then json! serializes it
            // into its parent. Canonicalization eagerly converts all five entry keys.
            let stage_keys = [
                "processed_auction_request",
                "bidder_request",
                "raw_bidder_response",
                "all_processed_bid_responses",
                "auction_response",
            ]
            .into_iter()
            .try_fold(0_u64, |sum, key| add([sum, length(key)?]))?;
            let constructor = add([
                dom(model, full)?,
                dom(model, writer)?,
                stage_keys,
                length("enrichment")?,
                length("analytics")?,
            ])?;
            add([
                times(2, dom(model, request)?)?,
                times(2, add([dom(model, full)?, constructor])?)?,
                dom(model, &json!({"fake_alias": "fake_aaa"}))?,
            ])
        }

        pub(super) fn measure_setup(
            rows: &[NativeLeaf],
            case: Case,
        ) -> Result<SetupFormula, Failure> {
            let model = Layouts { rows };
            model.validate()?;
            let request = request_literal();
            let full = canonical_policy_literal(case, true)?;
            let general = canonical_policy_literal(case, false)?;
            let config = to_value(direct_config(direct_policy(case, true)?))
                .map_err(|_error| Failure::UnsupportedCorpus)?;
            let alias = json!({"fake_alias": "fake_aaa"});
            let replies = reply_literals(case);
            let source_models = add([
                direct_request_heap(&model)?,
                direct_policy_heap(&model, case, true)?,
                // A second full policy safely covers either selected General-only or
                // full-recipient authoring, including their simultaneous ownership.
                direct_policy_heap(&model, case, true)?,
                dom(&model, &alias)?,
            ])?;
            // Exactly two admissions: installer entry and consuming Host::run.
            let guards = times(2, guard_cost(&model, case, &request, &full)?)?;
            let oracles = times(2, add([dom(&model, &request)?, dom(&model, &config)?])?)?;
            let response_bodies = replies.iter().try_fold(0_u64, |sum, value| {
                add([sum, dom(&model, value)?, serde_bytes(value)?])
            })?;
            // The receiver script constructs a second identical bidder response.
            // Charge it in both cases, together with the actual two-result backing.
            let bodies = add([
                response_bodies,
                dom(&model, &replies[0])?,
                serde_bytes(&replies[0])?,
                model.vector("BidderCallResult", 2)?,
            ])?;
            // Price this evaluator's own closed model construction/serialization too.
            let evaluation = add([
                dom(&model, &request)?,
                dom(&model, &full)?,
                dom(&model, &general)?,
                dom(&model, &config)?,
                dom(&model, &alias)?,
                replies
                    .iter()
                    .try_fold(0_u64, |sum, value| add([sum, dom(&model, value)?]))?,
                guard_cost(&model, case, &request, &full)?,
            ])?;
            let contracts =
                u64::try_from(resource_contracts().len()).map_err(|_error| Failure::Arithmetic)?;
            let qualification = add([
                model.vector("QualifiedModuleResources", 1)?,
                length("x86_64-unknown-linux-gnu")?,
                model.amortized("ModuleContract", contracts)?,
                model.amortized(
                    "NativeLeaf",
                    u64::try_from(rows.len()).map_err(|_error| Failure::Arithmetic)?,
                )?,
            ])?;
            let host = add([
                // The Mutex<FakeClockInner> pointee needs its actual native leaf.
                arc_bound(model.leaf("FakeClockMutex")?)?,
                arc_bound(model.leaf("FakeClock")?)?,
                arc_bound(model.leaf("FiniteTransport")?)?,
                arc_bound(model.leaf("PostExecutor")?)?,
                arc_bound(model.leaf("analytics_host")?)?,
                arc_bound(model.leaf("AuxGate")?)?,
                arc_bound(model.leaf("AuxWorkBudget")?)?,
                arc_bound(model.leaf("AuctionBudget")?)?,
                arc_bound(model.leaf("AdmissionGate")?)?,
                model.amortized("BidderImplementationBinding", 3)?,
            ])?;
            let cold_registry = registry_setup(&model)?;
            let executor_notify = executor_notify(&model)?;
            let initialization = add([
                times(2, source_models)?,
                times(2, config_wrapper(&model)?)?,
                guards,
                oracles,
                bodies,
                evaluation,
                qualification,
                host,
                endpoint_terms(&model)?.setup_validation,
            ])?;
            Ok(SetupFormula {
                initialization,
                cold_registry,
                executor_notify,
            })
        }

        // Actual owner-provided layouts; compiler casts only, without constructing
        // owners, measuring allocations or substituting fallback layout facts.

        pub(super) fn setup_native_leaves(
            mut rows: Vec<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            use auctioneer_config_data::types::{
                BidderImplementationBinding, BidderInfo, MediaType,
            };
            use auctioneer_provider::Bidder;
            use auctioneer_provider::module_resources::{ModuleContract, QualifiedModuleResources};
            use auctioneer_provider::test_support::fake_bidder::FakeBidder;
            use auctioneer_runtime::aux_work::AuxWorkBudget;
            use auctioneer_runtime::{AdmissionGate, AuctionBudget, AuxGate, FakeClock};
            use std::sync::atomic::AtomicBool;
            use std::thread::Thread;
            for (name, bytes, alignment) in fake_clock_layouts() {
                rows.push(NativeLeaf {
                    name,
                    bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                    alignment: u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?,
                });
            }
            rows.extend(super::finite_live::native_setup_rows()?);
            rows.extend([
                native::<(String, Value)>("StringValuePair")?,
                native::<(String, String)>("StringStringPair")?,
                native::<ModulePolicy>("ModulePolicy")?,
                native::<&BidderInfo>("RefBidderInfo")?,
                native::<Option<&str>>("OptionStr")?,
                native::<Box<dyn Bidder>>("BoxDynBidder")?,
                native::<BidderInfo>("BidderInfo")?,
                native::<FakeBidder<'static>>("FakeBidder")?,
                native::<MediaType>("MediaType")?,
                native::<Thread>("Thread")?,
                native::<AtomicBool>("AtomicBool")?,
                native::<FakeClock>("FakeClock")?,
                native::<QualifiedModuleResources>("QualifiedModuleResources")?,
                native::<ModuleContract<'static>>("ModuleContract")?,
                native::<NativeLeaf>("NativeLeaf")?,
                native::<AuxGate>("AuxGate")?,
                native::<AuxWorkBudget>("AuxWorkBudget")?,
                native::<AuctionBudget>("AuctionBudget")?,
                native::<AdmissionGate>("AdmissionGate")?,
                native::<BidderImplementationBinding>("BidderImplementationBinding")?,
            ]);
            Layouts { rows: &rows }.validate()?;
            Ok(rows)
        }

        pub(super) struct TcfOwnership {
            pub registry: u64,
            pub resident: u64,
            pub initialization: u64,
            pub context: u64,
            pub post_egress: u64,
        }

        pub(super) fn tcf_native_leaves(
            mut rows: Vec<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            use auctioneer_config_data::types::BidderMetadataDeclaration;
            use auctioneer_core::config::BidderOverrides;
            use auctioneer_privacy::gcl::CmpRecord;
            use auctioneer_privacy::gvl::{
                Feature, Gvl, Purpose, SpecialFeature, SpecialPurpose, Vendor,
            };
            use auctioneer_privacy::tcf::TcfString;
            use auctioneer_privacy::test_support::tc_encode::RangeEntrySpec;
            use auctioneer_provider::fake_synthetic::FakeBidder as TcfBidder;
            use auctioneer_provider::{
                Bidder, BidderConfigValidator, RegistryAlias, RegistryDefinition,
            };
            use std::sync::{Arc, atomic::AtomicPtr};
            rows.extend([
                native::<u8>("TcfU8")?,
                native::<u32>("TcfU32")?,
                native::<(u16, u16)>("TcfRangePair")?,
                native::<(u32, u32)>("TcfVersionPair")?,
                native::<((u32, u32), &'static [u8])>("TcfRawIndexEntry")?,
                native::<(usize, usize)>("TcfLruMapEntry")?,
                native::<usize>("TcfPointer")?,
                native::<AtomicPtr<()>>("TcfAtomicPointer")?,
                native::<Option<Gvl>>("TcfOptionGvl")?,
                native::<TcfString>("TcfString")?,
                native::<RangeEntrySpec>("TcfRangeEntry")?,
                native::<Vendor>("TcfVendor")?,
                native::<Purpose>("TcfPurpose")?,
                native::<SpecialFeature>("TcfSpecialFeature")?,
                native::<CmpRecord>("TcfCmpRecord")?,
                native::<BTreeMap<u16, Vendor>>("TcfVendorMap")?,
                native::<BTreeMap<u8, Purpose>>("TcfPurposeMap")?,
                native::<BTreeMap<u32, SpecialPurpose>>("TcfSpecialPurposeMap")?,
                native::<BTreeMap<u32, Feature>>("TcfFeatureMap")?,
                native::<BTreeMap<u8, SpecialFeature>>("TcfSpecialFeatureMap")?,
                native::<(u32, u32, Gvl)>("TcfStoreInput")?,
                native::<Arc<()>>("TcfArcPointer")?,
                native::<BidderOverrides>("TcfBidderOverrides")?,
                native::<RegistryAlias>("TcfRegistryAlias")?,
                native::<RegistryDefinition>("TcfRegistryDefinition")?,
                native::<BidderMetadataDeclaration>("TcfMetadataDeclaration")?,
                native::<(fn() -> Box<dyn Bidder>, Option<BidderConfigValidator>)>(
                    "TcfFactoryEntry",
                )?,
                native::<(Option<&str>, bool)>("TcfFactoryFeature")?,
                native::<TcfBidder<'static>>("TcfBidder")?,
            ]);
            let (bytes, alignment) = super::finite_tcf::transport_layout();
            let transport = rows
                .iter_mut()
                .find(|row| row.name == "FiniteTransport")
                .ok_or(Failure::MissingLayout("FiniteTransport"))?;
            transport.alignment = transport
                .alignment
                .max(u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?);
            transport.bytes = transport
                .bytes
                .max(u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?)
                .checked_next_multiple_of(transport.alignment)
                .ok_or(Failure::Arithmetic)?;
            let model = Layouts { rows: &rows };
            let values = [
                "TcfRegistryDefinition",
                "TcfRegistryAlias",
                "TcfMetadataDeclaration",
                "TcfFactoryEntry",
                "TcfFactoryFeature",
                "RefBidderInfo",
                "RefStr",
            ];
            let mut largest = NativeLeaf {
                name: "TcfRegistryValue",
                bytes: 0,
                alignment: 1,
            };
            for name in values {
                let field = model.leaf(name)?;
                largest.bytes = largest.bytes.max(field.bytes);
                largest.alignment = largest.alignment.max(field.alignment);
            }
            largest.bytes = largest
                .bytes
                .checked_next_multiple_of(largest.alignment)
                .ok_or(Failure::Arithmetic)?;
            rows.push(largest);
            Ok(rows)
        }

        fn tcf_hash(
            model: &Layouts<'_>,
            entry: &'static str,
            buckets: u64,
        ) -> Result<u64, Failure> {
            // The pinned GNU SSE2 Group has 16 control bytes. These are the
            // capacity-one/capacity-four branches, not a general table allowance.
            let item = model.leaf(entry)?;
            let alignment = item.alignment.max(16);
            let data = times(buckets, item.bytes)?
                .checked_next_multiple_of(alignment)
                .ok_or(Failure::Arithmetic)?;
            add([data, buckets, 16])?
                .checked_next_multiple_of(alignment)
                .ok_or(Failure::Arithmetic)
        }

        fn tcf_set_node(model: &Layouts<'_>, key: &'static str) -> Result<u64, Failure> {
            let mut keys = model.leaf(key)?;
            keys.bytes = times(11, keys.bytes)?;
            // BTreeSet's [MaybeUninit<()>; 11] value array has zero storage.
            // Charge the allocating node's headers and keys, not a ZST leaf.
            Layouts::slots(&[
                model.leaf("BTreeParent")?,
                model.leaf("MaybeU16")?,
                model.leaf("U16")?,
                keys,
            ])
        }

        fn tcf_authority(model: &Layouts<'_>) -> Result<u64, Failure> {
            use auctioneer_privacy::gvl::GVL_PARSE_CACHE_MAX_ENTRIES;
            if GVL_PARSE_CACHE_MAX_ENTRIES != 4 {
                return Err(Failure::UnsupportedCorpus);
            }
            let inner = slot_leaf(
                "TcfGvlInner",
                &[
                    model.leaf("TcfU32")?,
                    model.leaf("TcfU32")?,
                    model.leaf("TcfU32")?,
                    model.leaf("TcfVendorMap")?,
                    model.leaf("TcfPurposeMap")?,
                    model.leaf("TcfSpecialPurposeMap")?,
                    model.leaf("TcfFeatureMap")?,
                    model.leaf("TcfSpecialFeatureMap")?,
                ],
            )?;
            let cell = slot_leaf(
                "TcfOnceCell",
                &[model.leaf("TcfAtomicPointer")?, model.leaf("TcfOptionGvl")?],
            )?;
            let entry = Layouts::slots(&[
                model.leaf("TcfVersionPair")?,
                model.leaf("TcfArcPointer")?,
                model.leaf("TcfPointer")?,
                model.leaf("TcfPointer")?,
            ])?;
            add([
                arc_bound(inner)?,
                model.node("U16", "TcfVendor")?,
                model.node("TcfU8", "TcfPurpose")?,
                model.node("TcfU8", "TcfSpecialFeature")?,
                times(2, tcf_set_node(model, "TcfU8")?)?,
                length("Vendor")?,
                times(10, length("Purpose")?)?,
                length("Geolocation")?,
                tcf_hash(model, "TcfRawIndexEntry", 4)?,
                tcf_hash(model, "TcfLruMapEntry", 8)?,
                times(3, entry)?,
                arc_bound(cell)?,
                model.node("U16", "TcfCmpRecord")?,
            ])
        }

        fn tcf_registry(model: &Layouts<'_>) -> Result<(u64, u64), Failure> {
            let infos = auctioneer_config_data::bidders();
            let count = add([
                u64::try_from(infos.len()).map_err(|_error| Failure::Arithmetic)?,
                u64::try_from(auctioneer_provider::bidder_declarations().len())
                    .map_err(|_error| Failure::Arithmetic)?,
                u64::try_from(auctioneer_provider::compiled_bidders().len())
                    .map_err(|_error| Failure::Arithmetic)?,
            ])?;
            let names = infos
                .iter()
                .try_fold(0_u64, |sum, info| add([sum, length(&info.name)?]))?;
            // catalog.rs has eleven map, three set and two Vec construction
            // sites. Outer catalog scans and ancestry walks each fit count.
            let transient = add([
                times(
                    16,
                    times(
                        times(count, count)?,
                        add([
                            model.node("String", "TcfRegistryValue")?,
                            model.amortized("TcfRegistryValue", count)?,
                        ])?,
                    )?,
                )?,
                times(2, names)?,
            ])?;
            let entry = slot_leaf(
                "TcfRegistryEntry",
                &[
                    model.leaf("RefBidderInfo")?,
                    model.leaf("OptionStr")?,
                    model.leaf("BoxDynBidder")?,
                ],
            )?;
            let mut fields = [
                model.leaf("BTreeParent")?,
                model.leaf("MaybeU16")?,
                model.leaf("U16")?,
                model.leaf("BidderName")?,
                entry,
            ];
            fields[3].bytes = times(11, fields[3].bytes)?;
            fields[4].bytes = times(11, fields[4].bytes)?;
            Ok((
                add([
                    Layouts::slots(&fields)?,
                    length("fake_wire_base")?,
                    model.leaf("TcfBidder")?.bytes,
                ])?,
                transient,
            ))
        }

        fn tcf_parse(model: &Layouts<'_>, bytes: u64) -> Result<u64, Failure> {
            // Public parse and production IndexedTcf paths are both overcovered:
            // two complete TcfString-sized pointees cover the two production Box
            // sites, including the smaller empty-restriction index header.
            add([
                times(2, model.vector("TcfString", 1)?)?,
                times(2, tcf_set_node(model, "TcfU8")?)?,
                times(2, model.amortized("TcfU8", bytes)?)?,
                model.vector("TcfRangePair", 1)?,
            ])
        }

        fn tcf_encode(model: &Layouts<'_>, bytes: u64) -> Result<u64, Failure> {
            add([
                model.vector("TcfU8", 1)?,
                model.vector("TcfU8", 11)?,
                model.vector("TcfU8", 1)?,
                model.vector("TcfRangeEntry", 1)?,
                times(5, model.amortized("TcfU8", bytes)?)?,
            ])
        }

        const TCF_CONFIG_SITES: &[&str] = &[
            "config.root",
            "modules.recipient_document",
            "modules.enrichment_list",
            "modules.analytics_list",
            "modules.enrichment_forbidden",
            "modules.analytics_forbidden",
            "modules.stage",
            "modules.settings",
            "modules.action",
            "modules.predicate",
            "modules.owner",
            "modules.mixed_stage",
            "modules.mixed_settings",
        ];

        pub(super) fn measure_tcf(
            rows: &[NativeLeaf],
            inputs: &AuctionResourceInputs,
            request: &Value,
            config: &Value,
            authority: &Value,
            consent_bytes: u64,
        ) -> Result<TcfOwnership, Failure> {
            use auctioneer_runtime::budget::{CONFIG_PARSE_FACTOR, PRIVACY_FIXED_BYTES};
            let model = Layouts { rows };
            model.validate()?;
            let base = measure_complete(rows, inputs)?;
            let setup_a = measure_setup(
                rows,
                Case::Processed {
                    writer_first: false,
                    raw: Action::Continue,
                    aggregate: Action::Continue,
                    final_selected: 1,
                },
            )?;
            let setup_b = measure_setup(rows, Case::Receiver)?;
            let (registry_resident, registry_initialization) = tcf_registry(&model)?;
            let ready = model.leaf("ReadyCallResults")?.bytes;
            let old = model.leaf("native_script_module_send_boxed")?.bytes;
            let future_excess = if ready > old {
                ready.checked_sub(old).ok_or(Failure::Arithmetic)?
            } else {
                0
            };
            let wire = length("fake_wire_base")?;
            let context = add([
                base.context,
                times(5, consent_bytes)?,
                // The closed TCF rows configure no raw/aggregate blocking reader.
                times(add([13, 2, 2, 1, 1])?, wire)?,
                model.node("String", "TcfBidderOverrides")?,
                wire,
                future_excess,
            ])?;
            let config_bytes = auctioneer_runtime::serialized_json_bytes(config)
                .map_err(|_error| Failure::Arithmetic)?;
            let config_constructors = times(
                3,
                add([
                    times(
                        u64::try_from(TCF_CONFIG_SITES.len())
                            .map_err(|_error| Failure::Arithmetic)?,
                        dom(&model, config)?,
                    )?,
                    times(CONFIG_PARSE_FACTOR, config_bytes)?,
                ])?,
            )?;
            let initialization = add([
                setup_a.initialization,
                setup_b.initialization,
                registry_initialization,
                config_constructors,
                times(7, add([dom(&model, request)?, dom(&model, config)?])?)?,
                times(6, tcf_encode(&model, consent_bytes)?)?,
                times(5, tcf_parse(&model, consent_bytes)?)?,
                times(6, dom(&model, authority)?)?,
                serde_bytes(authority)?,
                PRIVACY_FIXED_BYTES,
                model.vector("TcfStoreInput", 1)?,
                model.vector("TcfCmpRecord", 1)?,
                model.vector("RefStr", 1)?,
            ])?;
            Ok(TcfOwnership {
                registry: add([setup_a.cold_registry, registry_resident])?,
                resident: add([setup_a.executor_notify, tcf_authority(&model)?])?,
                initialization,
                context,
                post_egress: add([base.post_egress, future_excess])?,
            })
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum Action {
            Continue,
            Error,
            Exclude,
        }

        impl Action {
            fn literal(self) -> &'static str {
                match self {
                    Self::Continue => "continue",
                    Self::Error => "error",
                    Self::Exclude => "exclude",
                }
            }
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum Case {
            Processed {
                writer_first: bool,
                raw: Action,
                aggregate: Action,
                final_selected: u8,
            },
            Receiver,
            MaskOnlyReceiver,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum HostMode {
            FixedReadyUnrestricted,
            ConstructionAdvance { enrichment: bool },
            Unsupported,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum Drift {
            Request,
            Policy,
            Endpoint,
            Header,
            Alias,
            Flatten,
        }

        pub(super) struct Corpus {
            case: Case,
            request: BidRequest,
            policy: ModulePolicy,
            headers: RequestHeaders<'static>,
            aliases: Value,
            mode: HostMode,
        }

        fn request_literal() -> Value {
            json!({"id": "fake_module_auction", "imp": [{"id": "fake_imp",
                "banner": {"w": 300_u16, "h": 250_u16},
                "ext": {"prebid": {"bidder": {"fake_aaa": {}, "fake_alias": {}}}}}],
                "site": {"domain": "publisher.example", "publisher": {"id": "fake_account"}},
                "user": {"id": "fake_user"}, "device": {"ip": "198.51.100.42"},
                "regs": {"gdpr": 0_u8}})
        }

        fn policy_literal(case: Case) -> Result<Value, Failure> {
            let mut document = recipient_document(false, false);
            match case {
                Case::MaskOnlyReceiver => {
                    document["general"] = json!({
                        "processed_auction_request": ["fake_general_reader"],
                        "bidder_request": ["fake_general_writer"]
                    });
                    document["general_settings"] = json!({
                        "fake_general_reader": {"settings": {
                            "forbid_factory": false, "processed_action": "continue"}},
                        "fake_general_writer": {"settings": {
                            "forbid_factory": false, "receiver_action": "reject",
                            "receiver_when": "first_original_receiver"}}
                    });
                }
                Case::Receiver => {
                    document["general"] =
                        json!({"bidder_request": ["fake_general_receiver_writer"]});
                    document["general_settings"] = json!({"fake_general_receiver_writer": {
                        "settings": {"forbid_factory": false, "receiver_action": "block_receiver_name"}}});
                }
                Case::Processed {
                    writer_first,
                    raw,
                    aggregate,
                    final_selected,
                } => {
                    if !matches!(final_selected, 1 | 2) {
                        return Err(Failure::UnsupportedCorpus);
                    }
                    let order = if writer_first {
                        ["fake_general_writer", "fake_general_reader"]
                    } else {
                        ["fake_general_reader", "fake_general_writer"]
                    };
                    document["general"] = json!({"processed_auction_request": order,
                        "raw_bidder_response": ["fake_general_writer"],
                        "all_processed_bid_responses": ["fake_general_writer"],
                        "auction_response": ["fake_general_writer"]});
                    let mut writer = json!({"forbid_factory": false,
                        "processed_action": "block_receiver_names", "raw_action": raw.literal(),
                        "aggregate_action": aggregate.literal(), "final_selected": final_selected});
                    if raw == Action::Exclude {
                        writer["raw_index"] = json!(0_u8);
                    }
                    if aggregate == Action::Exclude {
                        writer["aggregate_index"] = json!(0_u8);
                    }
                    document["general_settings"] = json!({"fake_general_reader": {"settings": {
                        "forbid_factory": false, "processed_action": "exclude",
                        "processed_when": "present_user_id", "processed_index": 0_u8}},
                        "fake_general_writer": {"settings": writer}});
                }
            }
            Ok(document)
        }

        impl Corpus {
            pub(super) fn new(case: Case) -> Result<Self, Failure> {
                if case == Case::MaskOnlyReceiver {
                    return Err(Failure::UnsupportedCorpus);
                }
                Ok(Self {
                    case,
                    request: serde_json::from_value(request_literal())
                        .map_err(|_error| Failure::UnsupportedCorpus)?,
                    policy: serde_json::from_value(policy_literal(case)?)
                        .map_err(|_error| Failure::UnsupportedCorpus)?,
                    headers: RequestHeaders::default(),
                    aliases: json!({"fake_alias": "fake_aaa"}),
                    mode: HostMode::FixedReadyUnrestricted,
                })
            }

            pub(super) fn admit(&self) -> Result<(), Failure> {
                let headers = [
                    self.headers.referer,
                    self.headers.user_agent,
                    self.headers.dnt,
                    self.headers.sec_gpc,
                    self.headers.true_client_ip,
                    self.headers.x_forwarded_for,
                    self.headers.x_real_ip,
                    self.headers.remote_addr,
                    self.headers.content_encoding,
                ];
                if self.mode != HostMode::FixedReadyUnrestricted
                    || headers.iter().any(Option::is_some)
                    || !self.request.other.is_empty()
                    || self.aliases != json!({"fake_alias": "fake_aaa"})
                {
                    return Err(Failure::UnsupportedCorpus);
                }
                let expected: ModulePolicy = serde_json::from_value(policy_literal(self.case)?)
                    .map_err(|_error| Failure::UnsupportedCorpus)?;
                if to_value(&self.request).map_err(|_error| Failure::UnsupportedCorpus)?
                    != request_literal()
                    || to_value(&self.policy).map_err(|_error| Failure::UnsupportedCorpus)?
                        != to_value(expected).map_err(|_error| Failure::UnsupportedCorpus)?
                {
                    return Err(Failure::UnsupportedCorpus);
                }
                Ok(())
            }

            pub(super) fn with_mode(mut self, mode: HostMode) -> Self {
                self.mode = mode;
                self
            }

            pub(super) fn with_drift(mut self, drift: Drift) -> Result<Self, Failure> {
                match drift {
                    Drift::Request => self.request.id.push_str("_changed"),
                    Drift::Header => self.headers.sec_gpc = Some("1"),
                    Drift::Alias => self.aliases["fake_alias"] = json!("fake_bbb"),
                    Drift::Flatten => {
                        self.request
                            .other
                            .insert("id".into(), json!("fake_module_auction"));
                    }
                    Drift::Policy | Drift::Endpoint => {
                        let mut document =
                            to_value(&self.policy).map_err(|_error| Failure::UnsupportedCorpus)?;
                        if drift == Drift::Policy {
                            document["general"]["auction_response"] =
                                json!(["fake_general_reader"]);
                        } else {
                            document["analytics_settings"]["fake_analytics_recipient"]["settings"]
                                ["endpoint"] = json!("https://other.example.test/report");
                        }
                        self.policy = serde_json::from_value(document)
                            .map_err(|_error| Failure::UnsupportedCorpus)?;
                    }
                }
                Ok(self)
            }
        }
    }

    // Independent unit-leaf oracle. Remove the old two processed views,
    // both table allocations (2 and 4), and the old response views from 2683.
    // Capture media once, plus two proposal/retained index pairs, instead of
    // two complete media captures. Arc allocations are priced independently:
    // one owned snapshot plus four possible response-reference roots.
    const GENERAL_A_UNIT_WITHOUT_ARCS: u64 = (2683 - 2 * 79 - (2 + 4) - (2 * 15 + 20))
        + 2 * 18
        + (1 + 2 + (2 + 2 + 18 + 5 + 1) + 2 * (1 + 1))
        + 2
        + (2 * 11 + 22)
        + 2 * 2
        + (1 + 2 * 6 + 6);

    #[test]
    fn finite_general_formula_covers_both_closed_programs() {
        use finite_fixture::{Action, Case, Corpus, arithmetic_leaves, measure};
        use std::sync::atomic::AtomicUsize;
        // Uniform unit operands are an independent arithmetic oracle, not native ABI facts.
        let formula = measure(&arithmetic_leaves()).unwrap();
        // The native Arc header has two atomic words. The unit payload rounds
        // its requested allocation to a third word; no production getter is used.
        let unit_root_arc = u64::try_from(size_of::<AtomicUsize>())
            .unwrap()
            .checked_mul(3)
            .unwrap();
        let general_a = GENERAL_A_UNIT_WITHOUT_ARCS
            .checked_add(unit_root_arc.checked_mul(5).unwrap())
            .unwrap();
        // Unchanged B terms: 1869. Two receiver views: 2*14. No retention.
        let general_b = 1869 + 2 * 14 + 2 * 2;
        assert_eq!(
            (formula.general_a, formula.general_b, formula.reuse),
            (general_a, general_b, general_a)
        );
        assert_eq!(formula.diagnostic_context, 200_704);
        assert_eq!(
            formula.complete_general_context,
            200_704_u64.checked_add(general_a).unwrap()
        );
        // Literal component oracles cannot be masked by unrelated Context terms.
        let mut warning_rows = arithmetic_leaves();
        assert_eq!(
            finite_fixture::enrichment_warning_storage(&warning_rows),
            Ok(168)
        );
        let warning_leaf = warning_rows
            .iter_mut()
            .find(|row| row.name == "ErrorEntry")
            .unwrap();
        warning_leaf.bytes = 32;
        warning_leaf.alignment = 8;
        assert_eq!(
            finite_fixture::enrichment_warning_storage(&warning_rows),
            Ok(1640)
        );
        assert_eq!(
            (
                formula.endpoints.authoring,
                formula.endpoints.runtime,
                formula.endpoints.module_sink,
                formula.endpoints.per_recipient,
            ),
            (754, 351, 230, 1335),
        );
        assert_eq!(formula.endpoints.auction, 2089);
        assert_eq!(formula.endpoints.post_egress, 581);
        assert_eq!(formula.endpoints.setup_validation, 1508);
        Corpus::new(Case::Receiver).unwrap().admit().unwrap();
        for writer_first in [false, true] {
            for raw in [Action::Continue, Action::Error, Action::Exclude] {
                for aggregate in [Action::Continue, Action::Error, Action::Exclude] {
                    for final_selected in [1, 2] {
                        Corpus::new(Case::Processed {
                            writer_first,
                            raw,
                            aggregate,
                            final_selected,
                        })
                        .unwrap()
                        .admit()
                        .unwrap();
                    }
                }
            }
        }
    }

    #[test]
    fn finite_general_formula_refuses_layout_drift_and_overflow() {
        use finite_fixture::{
            Failure, admit_mask_only_receiver, arithmetic_leaves, measure, native_leaves,
        };
        use std::sync::atomic::AtomicUsize;
        assert_eq!(
            measure(&[]),
            Err(Failure::MissingLayout("prepared_modules"))
        );
        let original = arithmetic_leaves();
        assert_eq!(admit_mask_only_receiver(&original), Ok(()));
        assert_eq!(
            admit_mask_only_receiver(&[]),
            Err(Failure::MissingLayout("prepared_modules"))
        );
        let mut insufficient = original.clone();
        insufficient
            .iter_mut()
            .find(|row| row.name == "ScopedImpression")
            .unwrap()
            .bytes = u64::from(u32::MAX);
        assert_eq!(
            admit_mask_only_receiver(&insufficient),
            Err(Failure::UnsupportedCorpus)
        );
        let mut receiver_overflow = original.clone();
        receiver_overflow
            .iter_mut()
            .find(|row| row.name == "Usize")
            .unwrap()
            .bytes = u64::MAX;
        assert_eq!(
            admit_mask_only_receiver(&receiver_overflow),
            Err(Failure::Arithmetic)
        );
        let mut missing = original.clone();
        missing.retain(|row| row.name != "CandidateIdsMap");
        assert_eq!(
            measure(&missing),
            Err(Failure::MissingLayout("CandidateIdsMap"))
        );
        let mut unboxed = original.clone();
        unboxed.retain(|row| row.name != "GeneralPlan");
        assert_eq!(
            measure(&unboxed),
            Err(Failure::MissingLayout("GeneralPlan"))
        );
        let mut missing_root = original.clone();
        missing_root.retain(|row| row.name != "OwnedRoot");
        assert_eq!(
            measure(&missing_root),
            Err(Failure::MissingLayout("OwnedRoot"))
        );
        let mut missing_references = original.clone();
        missing_references.retain(|row| row.name != "RootReferences");
        assert_eq!(
            measure(&missing_references),
            Err(Failure::MissingLayout("RootReferences"))
        );
        let mut aligned_root = original.clone();
        let root = aligned_root
            .iter_mut()
            .find(|row| row.name == "OwnedRoot")
            .unwrap();
        root.bytes = 64;
        root.alignment = 64;
        // Both atomic counters precede a 64-byte-aligned payload. The prefix
        // pads to 64, then the payload occupies the other 64 requested bytes.
        assert_eq!(
            measure(&aligned_root).unwrap().general_a,
            GENERAL_A_UNIT_WITHOUT_ARCS
                .checked_add(
                    u64::try_from(size_of::<AtomicUsize>())
                        .unwrap()
                        .checked_mul(12)
                        .unwrap()
                )
                .unwrap()
                .checked_add(128)
                .unwrap()
        );
        let mut root_overflow = original.clone();
        root_overflow
            .iter_mut()
            .find(|row| row.name == "OwnedRoot")
            .unwrap()
            .bytes = u64::MAX;
        assert_eq!(measure(&root_overflow), Err(Failure::Arithmetic));
        let mut duplicate = original.clone();
        duplicate.push(original[0]);
        assert_eq!(
            measure(&duplicate),
            Err(Failure::DuplicateLayout("prepared_modules"))
        );
        let mut malformed = original.clone();
        malformed[0].alignment = 3;
        assert_eq!(
            measure(&malformed),
            Err(Failure::InvalidLayout("prepared_modules"))
        );
        let mut overflowing = original;
        let cold = overflowing
            .iter_mut()
            .find(|row| row.name == "IpNetwork")
            .unwrap();
        cold.bytes = u64::MAX;
        assert_eq!(measure(&overflowing), Err(Failure::Arithmetic));
        assert_eq!(
            native_leaves(None),
            Err(Failure::MissingLayout("IpNetwork"))
        );
    }

    #[test]
    fn finite_general_corpus_refuses_drift_and_unreviewed_installation() {
        use finite_fixture::{
            Action, Case, Corpus, Drift, Failure, GeneralCorpus, HostMode, arithmetic_leaves,
        };
        use finite_live::{NativeEvidence, install};
        let leaves = arithmetic_leaves();
        let original = GeneralCorpus::with_recipients(Case::Receiver).unwrap();
        assert_eq!(original.admit(), Ok(()));
        assert_eq!(
            install(&original, NativeEvidence::UnreviewedLayouts(&leaves)).err(),
            Some(Failure::MissingLayout("reviewed native binding"))
        );
        let unavailable = original.with_mode(HostMode::Unsupported);
        assert_eq!(
            install(&unavailable, NativeEvidence::UnreviewedLayouts(&leaves)).err(),
            Some(Failure::UnsupportedCorpus)
        );
        let processed = Case::Processed {
            writer_first: true,
            raw: Action::Error,
            aggregate: Action::Exclude,
            final_selected: 2,
        };
        for case in [Case::Receiver, processed] {
            assert_eq!(
                GeneralCorpus::with_recipients(case).unwrap().admit(),
                Ok(())
            );
            for drift in [
                Drift::Request,
                Drift::Policy,
                Drift::Endpoint,
                Drift::Header,
                Drift::Alias,
                Drift::Flatten,
            ] {
                let modified = GeneralCorpus::with_recipients(case)
                    .unwrap()
                    .with_drift(drift)
                    .unwrap();
                assert_eq!(modified.admit(), Err(Failure::UnsupportedCorpus));
                assert_eq!(
                    install(&modified, NativeEvidence::UnreviewedLayouts(&leaves)).err(),
                    Some(Failure::UnsupportedCorpus)
                );
            }
        }
        assert_eq!(
            GeneralCorpus::with_recipients(Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Continue,
                final_selected: 0
            })
            .err(),
            Some(Failure::UnsupportedCorpus)
        );
        assert_eq!(
            GeneralCorpus::with_recipients(Case::MaskOnlyReceiver).err(),
            Some(Failure::UnsupportedCorpus)
        );
        assert_eq!(
            Corpus::new(Case::MaskOnlyReceiver).err(),
            Some(Failure::UnsupportedCorpus)
        );
        let mask_only = GeneralCorpus::new(Case::MaskOnlyReceiver).unwrap();
        assert_eq!(mask_only.admit(), Ok(()));
        assert_eq!(
            install(&mask_only, NativeEvidence::UnreviewedLayouts(&leaves)).err(),
            Some(Failure::MissingLayout("reviewed native binding"))
        );
        for drift in [
            Drift::Request,
            Drift::Policy,
            Drift::Header,
            Drift::Alias,
            Drift::Flatten,
        ] {
            let changed_mask = GeneralCorpus::new(Case::MaskOnlyReceiver)
                .unwrap()
                .with_drift(drift)
                .unwrap();
            assert_eq!(changed_mask.admit(), Err(Failure::UnsupportedCorpus));
        }
    }

    // Native-only fixture integration. Source/build identities, simulated host
    // facts and calculated storage remain distinct from physical qualification.
    mod finite_live {
        use super::finite_fixture::{
            Action, Case, Failure, GeneralCorpus, HostMode, NativeLeaf, SetupFormula,
            admit_mask_only_receiver, complete_native_leaves, construction_advance,
            construction_native_leaves, construction_registry_bytes, direct_config, measure,
            measure_complete, measure_setup, setup_native_leaves,
        };
        use auctioneer_config_data::types::BidderImplementationBinding;
        use auctioneer_core::auction::audit::CompletionStatus;
        use auctioneer_core::auction::{
            AuctionFunding, AuctionInput, AuctionResourceInputs, AuctionResourceProfile,
            AuctionServices, CompletedAuction, SchemaAllowance, prepare_auction,
        };
        use auctioneer_core::test_support::bidder_fixture;
        use auctioneer_exchange::test_support::enrichment_layouts;
        use auctioneer_exchange::{
            AuctionDeadline, BidderCall, BidderCallResult, BidderFanout, FanoutInternalError,
            resolve_tmax,
        };
        use auctioneer_openrtb::RequestHeaders;
        use auctioneer_privacy::{UnrestrictedHostRestrictions, gcl::Gcl, gvl::GvlStore};
        use auctioneer_provider::catalog::{
            CatalogBuildIdentity, CatalogOwner, CatalogRequirement, CatalogRequirements,
            CatalogStorage, QualifiedCatalogContribution, aggregate_catalog_costs,
        };
        use auctioneer_provider::module_resources::{
            ModuleDemand, ModuleResourceEnvelope, ModuleResourceRecord, ModuleResourceRequirements,
            QualifiedModuleResources,
        };
        use auctioneer_provider::{BidderHttpResponse, EntryPoint, module_settings};
        use auctioneer_runtime::test_support::alloc_track;
        use auctioneer_runtime::{
            AdmissionGate, AuctionBudget, Clock as _, FakeClock, MonotonicInstant, SeededRng,
        };
        use futures::executor::block_on;
        use serde_json::{json, to_value};
        use std::future::{Future, ready};
        use std::mem::{align_of, size_of};
        use std::num::NonZeroU64;
        use std::pin::Pin;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::time::Duration;

        type Returned = Result<Vec<BidderCallResult>, FanoutInternalError>;

        pub(super) fn native_setup_rows() -> Result<[NativeLeaf; 2], Failure> {
            fn row<T>(name: &'static str) -> Result<NativeLeaf, Failure> {
                Ok(NativeLeaf {
                    name,
                    bytes: u64::try_from(size_of::<T>()).map_err(|_error| Failure::Arithmetic)?,
                    alignment: u64::try_from(align_of::<T>())
                        .map_err(|_error| Failure::Arithmetic)?,
                })
            }
            let [
                (host_name, host_bytes, host_alignment),
                (_, executor_bytes, executor_alignment),
                ..,
            ] = super::native_script::layouts();
            let ready = row::<ReadyFanout>("ReadyFanout")?;
            let script = NativeLeaf {
                name: host_name,
                bytes: u64::try_from(host_bytes).map_err(|_error| Failure::Arithmetic)?,
                alignment: u64::try_from(host_alignment).map_err(|_error| Failure::Arithmetic)?,
            };
            let alignment = ready.alignment.max(script.alignment);
            let bytes = ready
                .bytes
                .max(script.bytes)
                .checked_next_multiple_of(alignment)
                .ok_or(Failure::Arithmetic)?;
            Ok([
                NativeLeaf {
                    name: "FiniteTransport",
                    bytes,
                    alignment,
                },
                NativeLeaf {
                    name: "PostExecutor",
                    bytes: u64::try_from(executor_bytes).map_err(|_error| Failure::Arithmetic)?,
                    alignment: u64::try_from(executor_alignment)
                        .map_err(|_error| Failure::Arithmetic)?,
                },
            ])
        }

        // Accepted test-host inputs, not an evidence authenticator. The installing
        // wrapper must bind the actual artifact and all source/corpus/setup owners
        // before constructing this value. No matcher fixture may supply these rows.
        pub(super) struct NativeBinding<'facts> {
            pub catalog: CatalogRequirements<'facts>,
            pub unchanged: [QualifiedCatalogContribution<'facts>; 3],
            pub registry_setup_storage_sha256: [u8; 32],
            pub context_storage_sha256: [u8; 32],
            pub ip_network: NativeLeaf,
            pub ip_archive_sha256: &'static str,
            pub ip_capture_tree: &'static str,
            pub execution: SimulatedExecutionFacts,
            pub reviewed_layout_dependencies: [u8; 32],
        }

        // Explicit bounded-test-host assumptions, not measurements, estimates from
        // policy timing, or physical target-readiness facts.
        pub(super) struct SimulatedExecutionFacts {
            pub maximum_sync_duration: Duration,
            pub maximum_stack_bytes: u64,
        }

        pub(super) enum NativeEvidence<'record, 'facts> {
            Reviewed(&'record NativeBinding<'facts>),
            UnreviewedLayouts(&'record [NativeLeaf]),
        }

        impl NativeBinding<'_> {
            pub(super) fn admit(&self) -> Result<(), Failure> {
                if !cfg!(all(
                    target_arch = "x86_64",
                    target_os = "linux",
                    target_env = "gnu"
                )) || self.catalog.build.target_abi != "x86_64-unknown-linux-gnu"
                    || self.execution.maximum_sync_duration.is_zero()
                    || self.execution.maximum_stack_bytes == 0
                    || self.context_storage_sha256 == [0; 32]
                    || self.registry_setup_storage_sha256 == [0; 32]
                    || self.context_storage_sha256 == self.registry_setup_storage_sha256
                    || self.ip_network
                        != (NativeLeaf {
                            name: "IpNetwork",
                            bytes: 18,
                            alignment: 1,
                        })
                    || self.ip_archive_sha256
                        != "289bb7ff13dd10460bfe67b27bd888ed3b4b36da3f8f4793d449c56a708d32c5"
                    || self.ip_capture_tree != "64605fe852296f7443b8208e25e536d922aeb869"
                    || self.reviewed_layout_dependencies == [0; 32]
                {
                    return Err(Failure::UnsupportedCorpus);
                }
                let owners = [
                    CatalogOwner::Metadata,
                    CatalogOwner::Validators,
                    CatalogOwner::Registry,
                ];
                for (record, expected) in self.unchanged.iter().zip(owners) {
                    if record.owner != expected
                        || record
                            .storage
                            .iter()
                            .any(|storage| storage.costs.context_per_auction_bytes != 0)
                    {
                        return Err(Failure::UnsupportedCorpus);
                    }
                }
                // This closed tuple explicitly starts from an unchanged/empty
                // extra Registry owner; never drop an unpriced legacy row.
                if !self.unchanged[2].storage.is_empty() {
                    return Err(Failure::UnsupportedCorpus);
                }
                Ok(())
            }
        }

        pub(super) fn reviewed_binding() -> NativeBinding<'static> {
            use super::super::fixture_identity as id;
            let build = CatalogBuildIdentity {
                target_abi: "x86_64-unknown-linux-gnu",
                features_sha256: id::FEATURES,
                toolchain_sha256: id::TOOLCHAIN,
                lock_sha256: id::LOCK,
            };
            let requirement = |source_sha256| CatalogRequirement {
                source_sha256,
                qualification_sha256: id::QUALIFICATION,
            };
            let catalog = CatalogRequirements {
                build,
                metadata: requirement(id::METADATA),
                validators: requirement(id::VALIDATORS),
                registry: requirement(id::REGISTRY),
                context: requirement(id::CONTEXT),
            };
            let unchanged = [
                (CatalogOwner::Metadata, catalog.metadata),
                (CatalogOwner::Validators, catalog.validators),
                (CatalogOwner::Registry, catalog.registry),
            ]
            .map(|(owner, required)| QualifiedCatalogContribution {
                owner,
                build,
                source_sha256: required.source_sha256,
                qualification_sha256: required.qualification_sha256,
                storage: &[],
            });
            NativeBinding {
                catalog,
                unchanged,
                registry_setup_storage_sha256: id::REGISTRY_STORAGE,
                context_storage_sha256: id::CONTEXT_STORAGE,
                ip_network: NativeLeaf {
                    name: "IpNetwork",
                    bytes: 18,
                    alignment: 1,
                },
                ip_archive_sha256: "289bb7ff13dd10460bfe67b27bd888ed3b4b36da3f8f4793d449c56a708d32c5",
                ip_capture_tree: "64605fe852296f7443b8208e25e536d922aeb869",
                reviewed_layout_dependencies: id::LAYOUT_DEPENDENCIES,
                execution: SimulatedExecutionFacts {
                    // Explicit test-host assumptions, not estimates, storage
                    // charges, timing-derived values or physical certificates.
                    maximum_sync_duration: Duration::from_secs(1),
                    maximum_stack_bytes: 0x1_0000,
                },
            }
        }

        pub(super) fn native_case(run: fn(&NativeBinding<'_>)) {
            let binding = reviewed_binding();
            if !cfg!(all(
                target_arch = "x86_64",
                target_os = "linux",
                target_env = "gnu"
            )) {
                let corpus = GeneralCorpus::with_recipients(Case::Receiver).unwrap();
                assert_eq!(
                    install(&corpus, NativeEvidence::Reviewed(&binding)).err(),
                    Some(Failure::UnsupportedCorpus)
                );
                return;
            }
            run(&binding);
        }

        fn host_leaves(
            corpus: &GeneralCorpus,
            binding: &NativeBinding<'_>,
            leaves: Vec<NativeLeaf>,
        ) -> Result<Vec<NativeLeaf>, Failure> {
            if !matches!(corpus.host_mode(), HostMode::ConstructionAdvance { .. }) {
                return Ok(leaves);
            }
            let advance = construction_advance(corpus.policy())?;
            let start = MonotonicInstant::now();
            let original =
                resolve_tmax(None, auctioneer_config_data::product_host_default(), start)
                    .map_err(|_error| Failure::UnsupportedCorpus)?;
            let elapsed = advance.checked_mul(2).ok_or(Failure::Arithmetic)?;
            let finished = start.checked_add(elapsed).ok_or(Failure::Arithmetic)?;
            if advance > binding.execution.maximum_sync_duration
                || finished >= original.deadline.deadline_at
            {
                return Err(Failure::UnsupportedCorpus);
            }
            construction_native_leaves(leaves)
        }

        fn host_setup(
            corpus: &GeneralCorpus,
            leaves: &[NativeLeaf],
        ) -> Result<SetupFormula, Failure> {
            let mut setup = measure_setup(leaves, corpus.case())?;
            if matches!(corpus.host_mode(), HostMode::ConstructionAdvance { .. }) {
                setup.cold_registry = setup
                    .cold_registry
                    .checked_add(construction_registry_bytes(leaves)?)
                    .ok_or(Failure::Arithmetic)?;
            }
            Ok(setup)
        }

        pub(super) fn install(
            corpus: &GeneralCorpus,
            evidence: NativeEvidence<'_, '_>,
        ) -> Result<AuctionResourceProfile, Failure> {
            install_with_analytics_capacity(corpus, evidence, true, false)
        }

        pub(super) fn install_without_analytics_capacity(
            corpus: &GeneralCorpus,
            evidence: NativeEvidence<'_, '_>,
        ) -> Result<AuctionResourceProfile, Failure> {
            install_with_analytics_capacity(corpus, evidence, false, false)
        }

        pub(super) fn install_two_analytics(
            corpus: &GeneralCorpus,
            evidence: NativeEvidence<'_, '_>,
        ) -> Result<AuctionResourceProfile, Failure> {
            install_with_analytics_capacity(corpus, evidence, true, true)
        }

        fn install_with_analytics_capacity(
            corpus: &GeneralCorpus,
            evidence: NativeEvidence<'_, '_>,
            analytics_capacity: bool,
            two_analytics: bool,
        ) -> Result<AuctionResourceProfile, Failure> {
            // Exact row/host admission happens before measurement, q, profile or copy.
            corpus.admit()?;
            let binding = match evidence {
                NativeEvidence::Reviewed(record) => record,
                NativeEvidence::UnreviewedLayouts(rows) => {
                    // Even successful arithmetic is not the required native record.
                    // This is the same entry point used by the executable positive.
                    measure(rows)?;
                    return Err(Failure::MissingLayout("reviewed native binding"));
                }
            };
            binding.admit()?;
            let [(name, bytes, alignment)] = enrichment_layouts();
            let warning = NativeLeaf {
                name,
                bytes: u64::try_from(bytes).map_err(|_error| Failure::Arithmetic)?,
                alignment: u64::try_from(alignment).map_err(|_error| Failure::Arithmetic)?,
            };
            let base_leaves = setup_native_leaves(complete_native_leaves(
                Some(binding.ip_network),
                Some(warning),
            )?)?;
            let leaves = host_leaves(corpus, binding, base_leaves)?;
            if corpus.case() == Case::MaskOnlyReceiver {
                admit_mask_only_receiver(&leaves)?;
            }
            // This tuple is for pure cap arithmetic, never a fallback executable profile.
            let caps = crate::config_funding_support::resource_inputs(
                auctioneer_runtime::CatalogResourceCosts::UNCHANGED,
            );
            let formula = analytics_population_bound(&leaves, &caps, two_analytics)?;
            let setup = host_setup(corpus, &leaves)?;
            let registry_storage = [CatalogStorage {
                identity: binding.registry_setup_storage_sha256,
                costs: auctioneer_runtime::CatalogResourceCosts {
                    resident_bytes: setup.cold_registry,
                    ..auctioneer_runtime::CatalogResourceCosts::UNCHANGED
                },
            }];
            let storage = [CatalogStorage {
                identity: binding.context_storage_sha256,
                costs: auctioneer_runtime::CatalogResourceCosts {
                    resident_bytes: setup.executor_notify,
                    initialization_bytes: setup.initialization,
                    context_per_auction_bytes: formula.context,
                    ..auctioneer_runtime::CatalogResourceCosts::UNCHANGED
                },
            }];
            let records = [
                binding.unchanged[0],
                binding.unchanged[1],
                QualifiedCatalogContribution {
                    storage: &registry_storage,
                    ..binding.unchanged[2]
                },
                QualifiedCatalogContribution {
                    owner: CatalogOwner::Context,
                    build: binding.catalog.build,
                    source_sha256: binding.catalog.context.source_sha256,
                    qualification_sha256: binding.catalog.context.qualification_sha256,
                    storage: &storage,
                },
            ];
            let costs = aggregate_catalog_costs(&binding.catalog, &records)
                .map_err(|_error| Failure::UnsupportedCorpus)?;
            let inputs = crate::config_funding_support::resource_inputs(costs);
            if inputs.limits != caps.limits
                || inputs.target != caps.target
                || inputs.outbound_meta_bytes != caps.outbound_meta_bytes
                || inputs.construction_costs != caps.construction_costs
                || inputs.product_default_bytes != caps.product_default_bytes
            {
                return Err(Failure::UnsupportedCorpus);
            }
            let post = NonZeroU64::new(formula.post_egress).ok_or(Failure::Arithmetic)?;
            if post.get() > inputs.limits.aux_route_peak_bytes {
                return Err(Failure::UnsupportedCorpus);
            }
            let qualified = qualify(
                corpus,
                binding,
                &inputs,
                &records,
                analytics_capacity.then_some(post),
            )?;
            AuctionResourceProfile::new(inputs, SchemaAllowance::Disabled)
                .map_err(|_error| Failure::UnsupportedCorpus)?
                .with_module_resources(qualified)
                .map_err(|_error| Failure::UnsupportedCorpus)
        }

        fn analytics_population_bound(
            leaves: &[NativeLeaf],
            caps: &AuctionResourceInputs,
            two_analytics: bool,
        ) -> Result<super::finite_fixture::CompleteFormula, Failure> {
            let mut formula = measure_complete(leaves, caps)?;
            if two_analytics {
                // Two complete copies dominate the two same-protocol recipients,
                // including collection minimums and retained/transient overlap.
                // This is population composition, never a measured-fit reserve.
                formula.context = formula.context.checked_mul(2).ok_or(Failure::Arithmetic)?;
                formula.post_egress = formula
                    .post_egress
                    .checked_mul(2)
                    .ok_or(Failure::Arithmetic)?;
            }
            Ok(formula)
        }

        fn qualify(
            corpus: &GeneralCorpus,
            binding: &NativeBinding<'_>,
            inputs: &AuctionResourceInputs,
            records: &[QualifiedCatalogContribution<'_>],
            post: Option<NonZeroU64>,
        ) -> Result<QualifiedModuleResources, Failure> {
            if records.len() != 4 {
                return Err(Failure::UnsupportedCorpus);
            }
            let envelope = ModuleResourceEnvelope {
                limits: inputs.limits,
                target: inputs.target,
                outbound_meta_bytes: inputs.outbound_meta_bytes,
                construction_costs: inputs.construction_costs,
                product_default_bytes: inputs.product_default_bytes,
                maximum_sync_duration: binding.execution.maximum_sync_duration,
                maximum_stack_bytes: binding.execution.maximum_stack_bytes,
            };
            let demand = ModuleDemand::measure(corpus.policy())
                .map_err(|_error| Failure::UnsupportedCorpus)?;
            let contracts = module_settings::resource_contracts();
            let domain = *demand.measured();
            // These are the same four computed owners used by resource_inputs;
            // the binder retains their complete totals, not a module-only delta.
            let record = ModuleResourceRecord {
                catalog: records,
                contracts,
                envelope,
                domain,
                post_egress_peak_bytes: post,
            };
            let qualified = QualifiedModuleResources::try_new(
                &ModuleResourceRequirements {
                    catalog: binding.catalog,
                    contracts,
                    envelope,
                    domain,
                    post_egress_peak_bytes: post,
                },
                Some(&record),
            )
            .map_err(|_error| Failure::QualificationUnavailable)?;
            qualified
                .admit_demand(&demand)
                .map_err(|_error| Failure::UnsupportedCorpus)?;
            Ok(qualified)
        }

        struct ReadyFanout {
            body: Vec<u8>,
            calls: AtomicUsize,
            both_names: AtomicUsize,
            base_only: AtomicUsize,
            alias_only: AtomicUsize,
        }

        impl ReadyFanout {
            fn new() -> Self {
                Self {
                    body: serde_json::to_vec(&json!({
                        "id": "fake_module_auction", "cur": "USD", "seatbid": [{
                            "seat": "fake_upstream", "bid": [{
                                "id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64,
                                "adm": "fake_creative", "crid": "fake_creative_id",
                                "w": 300_u32, "h": 250_u32, "mtype": 1_u8,
                            }],
                        }],
                    }))
                    .unwrap(),
                    calls: AtomicUsize::new(0),
                    both_names: AtomicUsize::new(0),
                    base_only: AtomicUsize::new(0),
                    alias_only: AtomicUsize::new(0),
                }
            }

            fn observe(&self, body: &[u8]) {
                // No parsing, copied request or retained payload in this finite host.
                let contains =
                    |needle: &[u8]| body.windows(needle.len()).any(|window| window == needle);
                self.both_names.fetch_add(
                    usize::from(contains(br#""badv":["fake_aaa","fake_alias"]"#)),
                    Ordering::SeqCst,
                );
                self.base_only.fetch_add(
                    usize::from(contains(br#""badv":["fake_aaa"]"#)),
                    Ordering::SeqCst,
                );
                self.alias_only.fetch_add(
                    usize::from(contains(br#""badv":["fake_alias"]"#)),
                    Ordering::SeqCst,
                );
            }
        }

        impl BidderFanout for ReadyFanout {
            // Spell the existing async-trait port directly so the actual Box
            // pointee is std::future::Ready<Returned>, available before erasure.
            fn send_all<'life0, 'async_trait>(
                &'life0 self,
                calls: Vec<BidderCall>,
                _deadline: AuctionDeadline,
            ) -> Pin<Box<dyn Future<Output = Returned> + 'async_trait>>
            where
                'life0: 'async_trait,
                Self: 'async_trait,
            {
                let mut results = Vec::with_capacity(calls.len());
                self.calls.fetch_add(calls.len(), Ordering::SeqCst);
                for call in calls {
                    self.observe(call.request.body());
                    assert!(u64::try_from(self.body.len()).unwrap() <= call.max_transport_bytes);
                    assert!(u64::try_from(self.body.len()).unwrap() <= call.max_decoded_bytes);
                    results.push(BidderCallResult {
                        transport_reach: auctioneer_exchange::TransportReach::Reached,
                        result: Ok(BidderHttpResponse::new(200, Vec::new(), self.body.clone())),
                        elapsed: Duration::ZERO,
                    });
                }
                Box::pin(ready(Ok(results)))
            }
        }

        struct Host {
            profile: AuctionResourceProfile,
            bindings: Vec<BidderImplementationBinding>,
            clock: FakeClock,
            rng: SeededRng,
            fanout: ReadyFanout,
        }

        impl Host {
            fn new(profile: AuctionResourceProfile) -> Self {
                // Its Arc<ThreadNotify> belongs to the explicit setup sum, not an
                // unpriced first auction/post block_on. Both run on this thread.
                block_on(ready(()));
                let registry = bidder_fixture::registry();
                Self {
                    profile,
                    bindings: registry
                        .infos()
                        .map(|info| BidderImplementationBinding {
                            bidder: info.name.as_str(),
                            implementation: registry.implementation(info.name.as_str()).unwrap(),
                        })
                        .collect(),
                    clock: FakeClock::new(time::OffsetDateTime::UNIX_EPOCH),
                    rng: SeededRng::new(42),
                    fanout: ReadyFanout::new(),
                }
            }

            fn services(&self) -> AuctionServices<'_> {
                AuctionServices {
                    resources: &self.profile,
                    product_host: auctioneer_config_data::product_host_default(),
                    product_account: auctioneer_config_data::product_account_default(),
                    bidders: bidder_fixture::registry(),
                    bidder_bindings: &self.bindings,
                    fanout: &self.fanout,
                    clock: &self.clock,
                    rng: &self.rng,
                    gvl_store: GvlStore::baked(),
                    gcl: Gcl::baked(),
                    restrictions: &UnrestrictedHostRestrictions,
                    credentials: None,
                    analytics_host: None,
                    request_start: self.clock.now_monotonic(),
                    outer_deadline: None,
                    now: self.clock.now(),
                    debug_requested: false,
                    entry_point: EntryPoint::Auction,
                }
            }

            fn run(&self, corpus: GeneralCorpus) -> (CompletedAuction, u64) {
                corpus.admit().unwrap();
                let (request, policy) = corpus.into_parts();
                let settings = direct_config(policy);
                let before_input = to_value(&request).unwrap();
                let before_settings = to_value(&settings).unwrap();
                let total = self.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(self.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&self.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                assert_eq!(ledger.in_use(), total);
                let preparation_baseline = alloc_track::reset_peak();
                let prepared = prepare_auction(
                    &settings,
                    AuctionInput::Typed {
                        request: &request,
                        headers: RequestHeaders::default(),
                    },
                    self.services(),
                    funding,
                )
                .unwrap();
                let preparation_peak = alloc_track::peak_since(preparation_baseline);
                assert_eq!(to_value(&request).unwrap(), before_input);
                assert_eq!(to_value(&settings).unwrap(), before_settings);
                drop(request);
                drop(settings);
                // Source/setup owners are separate. The sum covers preparation's
                // retained heap plus subsequent growth; serialization oracles do
                // not become hidden runtime allocation requests.
                let execution_baseline = alloc_track::reset_peak();
                let completed = block_on(prepared.run()).unwrap();
                let execution_peak = alloc_track::peak_since(execution_baseline);
                assert_eq!(ledger.in_use(), total);
                assert_eq!(gate.in_use(), 1);
                let growth = preparation_peak.checked_add(execution_peak).unwrap();
                // This is an upper bound for the whole Context charge, including
                // its separately funded enrichment storage. Print the General-
                // only source bound independently; neither is fitted to growth.
                assert!(growth > 0);
                assert!(
                    growth
                        <= self
                            .profile
                            .inputs()
                            .catalog_costs
                            .context_per_auction_bytes
                );
                println!(
                    "finite General allocation: growth={growth}; non_context={}; context={}; complete_general_context={}",
                    total
                        .checked_sub(
                            self.profile
                                .inputs()
                                .catalog_costs
                                .context_per_auction_bytes
                        )
                        .unwrap(),
                    self.profile
                        .inputs()
                        .catalog_costs
                        .context_per_auction_bytes,
                    measure(
                        &super::finite_fixture::native_leaves(Some(reviewed_binding().ip_network))
                            .unwrap()
                    )
                    .unwrap()
                    .complete_general_context,
                );
                (completed, growth)
            }
        }

        fn processed_case(
            binding: &NativeBinding<'_>,
            writer_first: bool,
            raw: Action,
            aggregate: Action,
            final_selected: u8,
        ) {
            let corpus = GeneralCorpus::new(Case::Processed {
                writer_first,
                raw,
                aggregate,
                final_selected,
            })
            .unwrap();
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let host = Host::new(profile);
            let (mut completed, growth) = host.run(corpus);
            // The complete existing auction charge, not only its Context delta.
            assert!(growth <= host.profile.derived().auction_charges.total().unwrap());
            assert_eq!(host.fanout.calls.load(Ordering::SeqCst), 1);
            assert_eq!(host.fanout.both_names.load(Ordering::SeqCst), 1);
            assert_eq!(host.fanout.base_only.load(Ordering::SeqCst), 0);
            assert_eq!(host.fanout.alias_only.load(Ordering::SeqCst), 0);
            let outcome = completed.outcome();
            assert_eq!(outcome.request_id(), "fake_module_auction");
            assert_eq!(outcome.impression_ids(), ["fake_imp"]);
            let rejected = outcome.bidders().get("fake_aaa").unwrap();
            assert!(!rejected.dispatched);
            assert!(rejected.bids.is_empty());
            let [drop_warning] = rejected.warnings.as_slice() else {
                panic!("exactly one attributed General-drop warning expected");
            };
            assert_eq!(drop_warning.code, 10999);
            assert_eq!(drop_warning.message, "general policy rejected receiver");
            let alias = outcome.bidders().get("fake_alias").unwrap();
            assert_eq!(alias.implementation, Some("fake_protocol"));
            assert!(alias.dispatched);
            let excluded = raw == Action::Exclude || aggregate == Action::Exclude;
            assert_eq!(alias.bids.len(), usize::from(!excluded));
            assert_eq!(outcome.selected_bid(0).is_none(), excluded);
            if let Some(selected) = outcome.selected_bid(0) {
                assert_eq!(selected.requested_bidder.as_str(), "fake_alias");
                assert_eq!(selected.bid.bid.id, "fake_bid");
            }
            let warnings = || {
                outcome.response_material().prebid_warnings.iter().chain(
                    outcome
                        .bidders()
                        .values()
                        .flat_map(|bundle| &bundle.warnings),
                )
            };
            let discarded = warnings()
                .filter(|warning| warning.message == "general action discarded")
                .count();
            let callback_warnings = warnings()
                .filter(|warning| warning.message == "general callback failed")
                .count();
            let final_count = usize::from(!excluded);
            let invalid_empty_exclusion = raw == Action::Exclude && aggregate == Action::Exclude;
            let expected_discarded = usize::from(raw == Action::Error)
                .checked_add(usize::from(aggregate == Action::Error))
                .and_then(|count| count.checked_add(usize::from(invalid_empty_exclusion)))
                .unwrap();
            assert_eq!(discarded, expected_discarded);
            assert_eq!(
                callback_warnings,
                usize::from(usize::from(final_selected) != final_count)
            );
            completed.finish(CompletionStatus::Success);
        }

        pub(super) fn direct_host_boundary(binding: &NativeBinding<'_>) {
            use auctioneer_core::config::module_settings::RuntimeModuleSettings;
            use auctioneer_exchange::budgets::BidderBudgets;
            use auctioneer_exchange::context::{ModuleExecutionInput, RequestConstructionLimits};
            use auctioneer_exchange::scrub::DisclosureAudit;
            use auctioneer_exchange::{
                AccountSource, AliasMap, AuctionContext, AuctionPlan, BootEnvelope,
                ResolvedAccount, ResolvedAliases, run_auction,
            };
            use auctioneer_openrtb::{PrepareLimits, prepare};
            use auctioneer_provider::BidderName;
            use auctioneer_provider::general::{self, GeneralPlan};
            use auctioneer_provider::module_resources::ModuleExecutionSelection;
            use auctioneer_provider::test_support::fake_general::settings_constructions;
            use auctioneer_runtime::ChargeKind;
            use std::collections::{BTreeMap, BTreeSet};
            for (with_host, with_analytics, short_phase) in [
                (false, false, None),
                (true, false, None),
                (false, true, None),
                (true, true, None),
                (true, false, Some(ChargeKind::Projection)),
                (true, false, Some(ChargeKind::Response)),
            ] {
                let logs = super::finite_tcf::LogScope::new();
                let corpus = GeneralCorpus::with_recipients(Case::Receiver).unwrap();
                corpus.admit().unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let host = Host::new(profile);
                let (raw, policy) = corpus.into_parts();
                let limits = host.profile.inputs().limits;
                let normalized = prepare(
                    raw,
                    &RequestHeaders::default(),
                    &PrepareLimits {
                        max_impressions: u32::from(limits.max_impressions_per_auction),
                        max_copied_header_bytes: limits.max_copied_header_bytes,
                    },
                )
                .unwrap();
                let settings = RuntimeModuleSettings::project(&policy);
                let checked =
                    GeneralPlan::try_new(&policy.general, general::registrations()).unwrap();
                let mut aliases = AliasMap::default();
                aliases
                    .bases
                    .insert(BidderName::new("fake_alias"), BidderName::new("fake_aaa"));
                let plan = AuctionPlan::new(
                    ResolvedAliases::wrap(aliases),
                    BTreeSet::new(),
                    BTreeMap::from([(
                        BidderName::new("fake_aaa"),
                        BidderBudgets {
                            max_transport_bytes: limits.max_transport_bytes,
                            max_decoded_bytes: limits.max_decoded_bytes,
                        },
                    )]),
                    BTreeMap::new(),
                )
                .with_boot_envelope(BootEnvelope {
                    max_transport_bytes: limits.max_transport_bytes,
                    max_decoded_bytes: limits.max_decoded_bytes,
                    construction_costs: host.profile.inputs().construction_costs,
                })
                .with_general_plan(checked);
                let analytics = policy
                    .analytics
                    .iter()
                    .map(|key| {
                        auctioneer_provider::analytics::registrations()
                            .iter()
                            .find(|owner| owner.key == key.as_str())
                            .unwrap()
                    })
                    .collect::<Vec<_>>();
                let input = ModuleExecutionInput::try_new(
                    host.profile.module_resources().unwrap(),
                    ModuleExecutionSelection::new(
                        settings.as_view(),
                        plan.general_plan(),
                        &[],
                        if with_analytics { &analytics } else { &[] },
                    ),
                    policy.request_timing,
                    policy.analytics_timing,
                )
                .unwrap();
                let charges = host.profile.derived().auction_charges;
                let ledger = Arc::new(AuctionBudget::new(charges.total().unwrap()));
                let gate = AdmissionGate::new(limits.max_concurrent_auctions);
                let permit = gate.try_acquire().unwrap();
                let mut receipt_slots = charges.prepay_owned(&ledger).unwrap().map(Some);
                if let Some(kind) = short_phase {
                    let position = receipt_slots
                        .iter()
                        .position(|row| row.as_ref().unwrap().kind() == kind)
                        .unwrap();
                    drop(receipt_slots[position].take().unwrap());
                    let bytes = if kind == ChargeKind::Projection {
                        host.profile
                            .module_resources()
                            .unwrap()
                            .catalog_costs()
                            .context_per_auction_bytes
                            .checked_sub(1)
                            .unwrap()
                    } else {
                        // Independent request-only bookkeeping oracle: response,
                        // two names, one disabled-debug warning and one impression.
                        // This funds every pre-send checkpoint, but no decoded body.
                        let wire = (19_u64 + 128 + 2 * 128 + 2 * (8 + 10) + 32)
                            .checked_add(u64::try_from("debug disabled for account".len()).unwrap())
                            .unwrap();
                        let owned = u64::try_from(
                            size_of::<String>()
                                .checked_add(size_of::<
                                    Option<auctioneer_exchange::targeting::Winner>,
                                >())
                                .unwrap(),
                        )
                        .unwrap()
                        .checked_add(8 + 8 + 10)
                        .unwrap();
                        wire.checked_add(56 * 384)
                            .unwrap()
                            .checked_mul(4)
                            .unwrap()
                            .checked_add(owned)
                            .unwrap()
                            .checked_add(
                                auctioneer_runtime::debug_budget::debug_peak_bytes(
                                    u32::try_from(
                                        auctioneer_config_data::product_host_default()
                                            .resource_limits
                                            .max_outbound_requests,
                                    )
                                    .unwrap(),
                                )
                                .unwrap(),
                            )
                            .unwrap()
                    };
                    receipt_slots[position] = Some(ledger.try_reserve_owned(kind, bytes).unwrap());
                }
                let receipts = receipt_slots.map(Option::unwrap);
                let held = ledger.in_use();
                let account = ResolvedAccount {
                    id: "fake_account".to_owned(),
                    source: AccountSource::Provided,
                    config: auctioneer_config_data::product_account_default(),
                };
                let mut context = AuctionContext::with_request_start(
                    host.clock.now_monotonic(),
                    auctioneer_config_data::product_host_default(),
                    &account,
                    bidder_fixture::registry(),
                    &host.fanout,
                    &host.clock,
                    &host.rng,
                    GvlStore::baked(),
                    Gcl::baked(),
                    host.clock.now(),
                    true,
                );
                context.bidder_bindings = &host.bindings;
                context.modules = Some(&input);
                context.projection_reservation = receipts
                    .iter()
                    .find(|row| row.kind() == ChargeKind::Projection);
                context.response_reservation = receipts
                    .iter()
                    .find(|row| row.kind() == ChargeKind::Response);
                context.construction_limits = Some(RequestConstructionLimits {
                    max_nodes: u64::from(limits.max_parsed_nodes),
                    max_serialized_bytes: limits.inbound_request_bytes,
                    reusable_scratch_bytes: host
                        .profile
                        .inputs()
                        .construction_costs
                        .reusable_scratch_bytes,
                    retained_per_scope_bytes: host
                        .profile
                        .inputs()
                        .construction_costs
                        .retained_per_scope_bytes,
                });
                context.host_restrictions = with_host.then_some(
                    &UnrestrictedHostRestrictions as &dyn auctioneer_privacy::HostRestrictionSource,
                );
                let before_factories = settings_constructions();
                let result = block_on(run_auction(
                    &normalized,
                    &context,
                    &plan,
                    &mut DisclosureAudit::default(),
                ));
                if let Some(kind) = short_phase {
                    assert!(
                        matches!(result, Err(auctioneer_exchange::AuctionError::Resource(
                        auctioneer_runtime::ResourceError::Exhausted { kind: actual }
                    )) if actual == kind)
                    );
                    let sent = kind == ChargeKind::Response;
                    assert_eq!(
                        host.fanout.calls.load(Ordering::SeqCst),
                        if sent { 2 } else { 0 }
                    );
                    assert_eq!(settings_constructions() > before_factories, sent);
                    assert_eq!(ledger.in_use(), held);
                    drop(context);
                    drop(receipts);
                    assert_eq!(ledger.in_use(), 0);
                    assert_eq!(gate.in_use(), 1);
                    drop(permit);
                    assert_eq!(gate.in_use(), 0);
                    continue;
                }
                let result = result.unwrap();
                assert_eq!(result.is_general_rejected(), !with_host);
                assert_eq!(result.selected_bid(0).is_some(), with_host);
                assert_eq!(host.fanout.calls.load(Ordering::SeqCst) != 0, with_host);
                if with_host {
                    assert!(settings_constructions() > before_factories);
                } else {
                    assert_eq!(settings_constructions(), before_factories);
                }
                assert_eq!(logs.counts().missing, usize::from(!with_host));
                assert_eq!(
                    result
                        .response_material()
                        .prebid_warnings
                        .iter()
                        .filter(|warning| warning.message == "debug disabled for account")
                        .count(),
                    1
                );
                assert_eq!(ledger.in_use(), charges.total().unwrap());
                if with_host {
                    drop(result);
                } else {
                    let response = result.into_bid_response().unwrap();
                    assert_eq!(
                        to_value(&response).unwrap(),
                        json!({
                            "id": "fake_module_auction", "seatbid": [], "nbr": 0,
                            "ext": {"tmaxrequest": 1000, "prebid": {"auctiontimestamp": 0},
                                "warnings": {"prebid": [{"code": 10002,
                                    "message": "debug disabled for account"}]}}
                        })
                    );
                    drop(response);
                }
                drop(context);
                drop(receipts);
                assert_eq!(ledger.in_use(), 0);
                assert_eq!(gate.in_use(), 1);
                drop(permit);
                assert_eq!(gate.in_use(), 0);
            }
        }

        pub(super) fn processed_orders(binding: &NativeBinding<'_>) {
            for writer_first in [false, true] {
                for raw in [Action::Continue, Action::Error, Action::Exclude] {
                    for aggregate in [Action::Continue, Action::Error, Action::Exclude] {
                        for final_selected in [1, 2] {
                            processed_case(binding, writer_first, raw, aggregate, final_selected);
                        }
                    }
                }
            }
        }

        pub(super) fn receiver_writes(binding: &NativeBinding<'_>) {
            let corpus = GeneralCorpus::new(Case::Receiver).unwrap();
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let host = Host::new(profile);
            let (mut completed, growth) = host.run(corpus);
            assert!(growth <= host.profile.derived().auction_charges.total().unwrap());
            assert_eq!(host.fanout.calls.load(Ordering::SeqCst), 2);
            assert_eq!(host.fanout.both_names.load(Ordering::SeqCst), 0);
            assert_eq!(host.fanout.base_only.load(Ordering::SeqCst), 1);
            assert_eq!(host.fanout.alias_only.load(Ordering::SeqCst), 1);
            for name in ["fake_aaa", "fake_alias"] {
                let bundle = completed.outcome().bidders().get(name).unwrap();
                assert!(bundle.dispatched);
                assert_eq!(bundle.implementation, Some("fake_protocol"));
                assert_eq!(bundle.bids.len(), 1);
            }
            assert!(completed.outcome().selected_bid(0).is_some());
            completed.finish(CompletionStatus::Success);
            drop(completed);
            drop(host);
            mask_only_receiver(binding);
        }

        fn mask_only_receiver(binding: &NativeBinding<'_>) {
            let corpus = GeneralCorpus::new(Case::MaskOnlyReceiver).unwrap();
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let host = Host::new(profile);
            let (mut completed, growth) = host.run(corpus);
            assert!(growth <= host.profile.derived().auction_charges.total().unwrap());
            let outcome = completed.outcome();
            assert!(!outcome.is_general_rejected());
            assert_eq!(outcome.request_id(), "fake_module_auction");
            assert_eq!(outcome.impression_ids(), ["fake_imp"]);
            let rejected = outcome.bidders().get("fake_aaa").unwrap();
            assert!(
                !rejected.dispatched,
                "mask-only receiver must reject original receiver zero"
            );
            assert!(rejected.bids.is_empty());
            let [drop_warning] = rejected.warnings.as_slice() else {
                panic!("exactly one attributed General-drop warning expected");
            };
            assert_eq!(drop_warning.code, 10999);
            assert_eq!(drop_warning.message, "general policy rejected receiver");
            let sibling = outcome.bidders().get("fake_alias").unwrap();
            assert!(sibling.dispatched);
            assert_eq!(sibling.implementation, Some("fake_protocol"));
            assert_eq!(sibling.bids.len(), 1);
            assert!(sibling.warnings.is_empty());
            assert!(outcome.response_material().prebid_warnings.is_empty());
            let selected = outcome.selected_bid(0).unwrap();
            assert_eq!(selected.requested_bidder.as_str(), "fake_alias");
            assert_eq!(selected.bid.bid.id, "fake_bid");
            assert_eq!(host.fanout.calls.load(Ordering::SeqCst), 1);
            assert_eq!(host.fanout.both_names.load(Ordering::SeqCst), 0);
            assert_eq!(host.fanout.base_only.load(Ordering::SeqCst), 0);
            assert_eq!(host.fanout.alias_only.load(Ordering::SeqCst), 0);
            completed.finish(CompletionStatus::Success);
        }
    }

    // Closed native script using the two exact endpoint literals and existing
    // host ports. It grants neither serving discovery nor physical readiness.
    mod native_script {
        use super::{ANALYTICS_ENDPOINT, ENRICHMENT_ENDPOINT};
        use auctioneer_config_data::modules::Role;
        use auctioneer_core::auction::{
            AnalyticsHost, AnalyticsStartError, CompletedResponse, CompletionStatus,
            PostEgressExecutor, PostEgressStart,
        };
        use auctioneer_core::test_support::module_layouts::LayoutFact;
        use auctioneer_exchange::module_transport::ModuleTransport;
        use auctioneer_exchange::{
            AuctionDeadline, BidderCall, BidderCallResult, BidderFanout, FanoutInternalError,
        };
        use auctioneer_provider::BidderHttpResponse;
        use auctioneer_runtime::aux_work::AuxWorkBudget;
        use auctioneer_runtime::{
            AuxGate, Clock, FakeClock, MonotonicInstant, ResolvedIsolateLimits,
        };
        use futures::future::LocalBoxFuture;
        use serde_json::json;
        use std::mem::{align_of, size_of};
        use std::ptr;
        use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, Ordering};
        use std::sync::{Arc, Mutex};
        use std::task::{Context, Poll, Waker};
        use std::time::Duration;

        type Batch = Result<Vec<BidderCallResult>, FanoutInternalError>;

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) struct Counts {
            pub enrichment: u32,
            pub analytics: u32,
            pub bidder_calls: u32,
        }

        struct Responses {
            enrichment: Option<BidderHttpResponse>,
            analytics: Option<BidderHttpResponse>,
            bidders: Option<Vec<BidderCallResult>>,
            counts: Counts,
        }

        // Exactly one prepared response per module, and one moved bidder batch.
        // No request/URL/body recording, cloning, response rebuilding or growing log.
        pub(super) struct Host {
            clock: Arc<FakeClock>,
            limits: ResolvedIsolateLimits,
            responses: Mutex<Responses>,
            enrichment_timeout_nanos: AtomicU64,
            analytics_pending: AtomicBool,
            receiver_blocks_expected: AtomicBool,
            boundary_tmax: Mutex<Option<&'static [u8]>>,
            analytics_terminal: AtomicU8,
        }

        impl Host {
            pub(super) fn new(
                clock: Arc<FakeClock>,
                limits: ResolvedIsolateLimits,
                bidder_results: Vec<BidderCallResult>,
            ) -> Self {
                assert!(
                    bidder_results.len() <= usize::try_from(limits.max_outbound_requests).unwrap()
                );
                Self {
                    clock,
                    limits,
                    responses: Mutex::new(Responses {
                        enrichment: Some(response("1", limits.max_parsed_nodes)),
                        analytics: Some(response("delivered", limits.max_parsed_nodes)),
                        bidders: Some(bidder_results),
                        counts: Counts {
                            enrichment: 0,
                            analytics: 0,
                            bidder_calls: 0,
                        },
                    }),
                    enrichment_timeout_nanos: AtomicU64::new(0),
                    analytics_pending: AtomicBool::new(false),
                    receiver_blocks_expected: AtomicBool::new(true),
                    boundary_tmax: Mutex::new(None),
                    analytics_terminal: AtomicU8::new(0),
                }
            }

            pub(super) fn boundary_case(
                &self,
                timeout_lateness: Option<Duration>,
                tmax: Option<&'static [u8]>,
            ) {
                self.receiver_blocks_expected.store(false, Ordering::SeqCst);
                *self.boundary_tmax.lock().unwrap() = tmax;
                self.enrichment_timeout_nanos.store(
                    timeout_lateness.map_or(0, |late| {
                        u64::try_from(late.as_nanos())
                            .unwrap()
                            .checked_add(1)
                            .unwrap()
                    }),
                    Ordering::SeqCst,
                );
            }

            pub(super) fn counts(&self) -> Counts {
                self.responses.lock().unwrap().counts
            }

            pub(super) fn hold_analytics(&self, pending: bool) {
                self.analytics_pending.store(pending, Ordering::SeqCst);
            }

            pub(super) fn expect_early_analytics(&self, rejected: bool) {
                self.analytics_terminal
                    .store(if rejected { 1 } else { 2 }, Ordering::SeqCst);
            }

            pub(super) fn replace_bidder_responses(&self, replies: Vec<BidderCallResult>) {
                assert!(
                    replies.len() <= usize::try_from(self.limits.max_outbound_requests).unwrap()
                );
                let mut responses = self.responses.lock().unwrap();
                assert_eq!(responses.counts.bidder_calls, 0);
                responses.bidders = Some(replies);
            }

            fn module_result(
                &self,
                role: Role,
                key: &'static str,
                calls: Vec<BidderCall>,
                cutoff: MonotonicInstant,
            ) -> Batch {
                let endpoint = match (role, key) {
                    (Role::Enrichment, "fake_enrichment_recipient") => ENRICHMENT_ENDPOINT,
                    (Role::Analytics, "fake_analytics_recipient") => ANALYTICS_ENDPOINT,
                    _ => return Err(FanoutInternalError::NoOutboundCapability),
                };
                Ok(self.take_module_result(role, endpoint, calls, cutoff))
            }

            fn take_module_result(
                &self,
                role: Role,
                endpoint: &str,
                calls: Vec<BidderCall>,
                cutoff: MonotonicInstant,
            ) -> Vec<BidderCallResult> {
                assert!(self.clock.now_monotonic() < cutoff);
                assert_eq!(calls.len(), 1);
                assert!(self.limits.max_outbound_requests >= 1);
                let call = calls.into_iter().next().expect("one script module call");
                assert_eq!(call.request.url(), endpoint);
                assert_eq!(call.request.method(), "POST");
                assert!(!call.request.body().is_empty());
                assert!(call.request.covered_imp_ids().next().is_none());
                assert!(call.timeout > Duration::ZERO);
                let mut headers = call.request.headers();
                assert_eq!(headers.next(), Some(("Content-Type", "application/json")));
                assert_eq!(headers.next(), None);
                let mut responses = self.responses.lock().expect("script response mutex");
                let reply = match role {
                    Role::Enrichment => {
                        assert!(!contains(call.request.body(), b"fake_user"));
                        let response = responses.enrichment.take().expect("one enrichment send");
                        assert_eq!(responses.counts.enrichment, 0);
                        responses.counts.enrichment = 1;
                        response
                    }
                    Role::Analytics => {
                        assert_analytics_body(
                            call.request.body(),
                            responses.counts.bidder_calls,
                            self.analytics_terminal.load(Ordering::SeqCst),
                        );
                        let response = responses.analytics.take().expect("one analytics send");
                        assert_eq!(responses.counts.analytics, 0);
                        responses.counts.analytics = 1;
                        response
                    }
                    Role::General => panic!("module_result rejects General"),
                };
                assert_response_caps(&reply, &call);
                vec![BidderCallResult {
                    transport_reach: auctioneer_exchange::TransportReach::Reached,
                    result: Ok(reply),
                    elapsed: Duration::ZERO,
                }]
            }

            async fn module_batch(
                &self,
                role: Role,
                key: &'static str,
                calls: Vec<BidderCall>,
                cutoff: MonotonicInstant,
            ) -> Batch {
                let lateness = self.enrichment_timeout_nanos.load(Ordering::SeqCst);
                let result = self.module_result(role, key, calls, cutoff);
                if role == Role::Analytics {
                    std::future::poll_fn(|_context| {
                        if self.analytics_pending.load(Ordering::SeqCst) {
                            Poll::Pending
                        } else {
                            Poll::Ready(())
                        }
                    })
                    .await;
                }
                if role == Role::Enrichment && lateness != 0 {
                    drop(result?);
                    let wait = cutoff
                        .checked_duration_since(self.clock.now_monotonic())
                        .unwrap();
                    self.clock.advance(
                        wait.checked_add(Duration::from_nanos(lateness.checked_sub(1).unwrap()))
                            .unwrap(),
                    );
                    return Err(FanoutInternalError::NoOutboundCapability);
                }
                result
            }

            fn bidder_result(&self, calls: Vec<BidderCall>, deadline: AuctionDeadline) -> Batch {
                if self.clock.now_monotonic() >= deadline.deadline_at {
                    return Err(FanoutInternalError::NoOutboundCapability);
                }
                if calls.is_empty() {
                    return Ok(Vec::new());
                }
                Ok(self.take_bidder_results(calls))
            }

            fn take_bidder_results(&self, calls: Vec<BidderCall>) -> Vec<BidderCallResult> {
                let count = u32::try_from(calls.len()).expect("bounded script bidder calls");
                let receiver_scoped = calls.len() == 2;
                let mut base_seen = false;
                let mut alias_seen = false;
                let mut responses = self.responses.lock().expect("script response mutex");
                let results = responses.bidders.take().expect("one moved bidder batch");
                assert_eq!(results.len(), calls.len());
                responses.counts.bidder_calls = responses
                    .counts
                    .bidder_calls
                    .checked_add(count)
                    .filter(|total| *total <= self.limits.max_outbound_requests)
                    .expect("existing installed outbound call limit");
                for (call, result) in calls.into_iter().zip(&results) {
                    if let Some(fragment) = *self.boundary_tmax.lock().unwrap() {
                        assert!(
                            call.request
                                .body()
                                .windows(fragment.len().checked_add(1).unwrap())
                                .any(|window| {
                                    window.starts_with(fragment)
                                        && matches!(window.last(), Some(b',' | b'}'))
                                }),
                            "the bidder body must use the independent boundary-case tmax"
                        );
                    }
                    assert_eq!(
                        contains(call.request.body(), br#""context":1"#),
                        responses.counts.enrichment == 1
                            && self.enrichment_timeout_nanos.load(Ordering::SeqCst) == 0
                    );
                    if receiver_scoped && self.receiver_blocks_expected.load(Ordering::SeqCst) {
                        let base = contains(call.request.body(), br#""badv":["fake_aaa"]"#);
                        let alias = contains(call.request.body(), br#""badv":["fake_alias"]"#);
                        assert_ne!(base, alias);
                        base_seen |= base;
                        alias_seen |= alias;
                    }
                    if let Ok(response) = &result.result {
                        assert_response_caps(response, &call);
                    }
                }
                if receiver_scoped && self.receiver_blocks_expected.load(Ordering::SeqCst) {
                    assert_eq!((base_seen, alias_seen), (true, true));
                }
                results
            }

            async fn bidder_batch(
                &self,
                calls: Vec<BidderCall>,
                deadline: AuctionDeadline,
            ) -> Batch {
                self.bidder_result(calls, deadline)
            }
        }

        fn response(id: &str, max_parsed_nodes: u32) -> BidderHttpResponse {
            BidderHttpResponse::new(
                200,
                Vec::new(),
                serde_json::to_vec(&json!({"id": id})).unwrap(),
            )
            .within_node_budget(max_parsed_nodes)
        }

        fn contains(body: &[u8], fragment: &[u8]) -> bool {
            body.windows(fragment.len())
                .any(|window| window == fragment)
        }

        fn assert_analytics_body(body: &[u8], attempted: u32, terminal: u8) {
            if terminal != 0 {
                assert_early_analytics_body(body, attempted, terminal);
                return;
            }
            // Compact scalar fragments are not standalone JSON fixtures. Borrow
            // the existing wire bytes instead of allocating an oracle JSON tree.
            for fragment in [
                b"\"outcome\":\"bids\",".as_slice(),
                b"\"admitted\":2,",
                b"\"failed\":0,",
                b"\"elapsed\":{\"secs\":0,\"nanos\":0}",
            ] {
                assert!(contains(body, fragment));
            }
            // The enclosing completion control independently pins this count to
            // one or two calls for its frozen case, before and after handoff.
            let fields: &[&[u8]] = match attempted {
                1 => &[b"\"attempted\":1,", b"\"successful\":1,"],
                2 => &[b"\"attempted\":2,", b"\"successful\":2,"],
                _ => panic!("only the two frozen bidder populations are admitted"),
            };
            for fragment in fields {
                assert!(contains(body, fragment));
            }
            assert!(!contains(body, b"fake_user"));
        }

        fn assert_early_analytics_body(body: &[u8], attempted: u32, terminal: u8) {
            assert_eq!(attempted, 0);
            // Borrow scalar wire fragments: allocating/parsing an oracle tree
            // during funded delivery would contaminate its allocation observation.
            let (outcome, elapsed): (&[u8], &[u8]) = match terminal {
                1 => (
                    b"\"outcome\":\"general_rejected\",",
                    b"\"elapsed\":{\"secs\":0,\"nanos\":0}",
                ),
                2 => (
                    b"\"outcome\":\"no_bid\",",
                    b"\"elapsed\":{\"secs\":0,\"nanos\":20000000}",
                ),
                _ => panic!("only the two declared early terminal rows"),
            };
            for fragment in [
                outcome,
                elapsed,
                b"\"admitted\":2,",
                b"\"attempted\":0,",
                b"\"successful\":0,",
                b"\"failed\":0,",
            ] {
                assert!(
                    contains(body, fragment),
                    "early summary must retain its actual outcome and counts"
                );
            }
            assert!(!contains(body, b"fake_user"));
        }

        fn assert_response_caps(response: &BidderHttpResponse, call: &BidderCall) {
            let bytes = u64::try_from(response.body_len()).expect("script response length");
            assert!(bytes <= call.max_transport_bytes);
            assert!(bytes <= call.max_decoded_bytes);
        }

        // Explicit async-trait-lowered signatures avoid a second hidden async wrapper.
        // Each method boxes exactly the named concrete future reported below.
        impl ModuleTransport for Host {
            fn send_all<'host, 'task>(
                &'host self,
                role: Role,
                key: &'static str,
                calls: Vec<BidderCall>,
                cutoff: MonotonicInstant,
            ) -> LocalBoxFuture<'task, Batch>
            where
                'host: 'task,
                Self: 'task,
            {
                Box::pin(self.module_batch(role, key, calls, cutoff))
            }
        }

        impl BidderFanout for Host {
            fn module_transport(&self) -> Option<&dyn ModuleTransport> {
                Some(self)
            }

            fn module_transport_owned(self: Arc<Self>) -> Option<Arc<dyn ModuleTransport>> {
                Some(self)
            }

            fn send_all<'host, 'task>(
                &'host self,
                calls: Vec<BidderCall>,
                deadline: AuctionDeadline,
            ) -> LocalBoxFuture<'task, Batch>
            where
                'host: 'task,
                Self: 'task,
            {
                Box::pin(self.bidder_batch(calls, deadline))
            }
        }

        // A finite native lane, not a waiting slot or background queue. One accepted
        // factory is invoked on this test lane. Unexpected Pending is cancelled;
        // finished=false makes the caller's mandatory completion oracle fail.
        pub(super) struct Executor {
            started: AtomicBool,
            finished: AtomicBool,
            deferred: bool,
            start: Mutex<Option<PostEgressStart>>,
        }

        impl Executor {
            pub(super) fn new() -> Self {
                Self {
                    started: AtomicBool::new(false),
                    finished: AtomicBool::new(false),
                    deferred: false,
                    start: Mutex::new(None),
                }
            }

            pub(super) fn deferred() -> Self {
                Self {
                    deferred: true,
                    ..Self::new()
                }
            }

            pub(super) fn run_deferred(&self, host: &Host, pending: bool) {
                let start = self.start.lock().unwrap().take().unwrap();
                let mut local = start();
                let mut context = Context::from_waker(Waker::noop());
                if pending {
                    assert!(local.as_mut().poll(&mut context).is_pending());
                    assert_eq!(host.counts().analytics, 1);
                    host.clock.advance(Duration::from_millis(1));
                    host.hold_analytics(false);
                }
                assert!(local.as_mut().poll(&mut context).is_ready());
                self.finished.store(true, Ordering::SeqCst);
            }

            pub(super) fn state(&self) -> (bool, bool) {
                (
                    self.started.load(Ordering::SeqCst),
                    self.finished.load(Ordering::SeqCst),
                )
            }
        }

        impl PostEgressExecutor for Executor {
            fn try_start(&self, start: PostEgressStart) -> Result<(), AnalyticsStartError> {
                self.started
                    .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                    .map_err(|_started| AnalyticsStartError::CapacityUnavailable)?;
                let _: &dyn Send = &start;
                if self.deferred {
                    let mut slot = self.start.lock().unwrap();
                    assert!(slot.is_none());
                    *slot = Some(start);
                    return Ok(());
                }
                // Only the owned factory is Send. Its LocalBoxFuture is not required
                // to be Send, is never stored here, and never crosses this lane.
                let mut local: LocalBoxFuture<'static, ()> = start();
                let completed = matches!(
                    local.as_mut().poll(&mut Context::from_waker(Waker::noop())),
                    Poll::Ready(())
                );
                self.finished.store(completed, Ordering::SeqCst);
                Ok(())
            }
        }

        // Type checks only: no owner, factory or local future is constructed here.
        const _: () = {
            fn require_send_sync<T: Send + Sync>() {}
            fn require_send<T: Send>() {}

            let _: fn() = require_send_sync::<Host>;
            let _: fn() = require_send_sync::<Executor>;
            let _: fn() = require_send::<PostEgressStart>;
        };

        pub(super) fn assert_same_owner(host: &Arc<Host>) -> Arc<dyn ModuleTransport> {
            let fanout: &dyn BidderFanout = host.as_ref();
            let borrowed = fanout.module_transport().expect("same host borrowed port");
            let owned = Arc::clone(host)
                .module_transport_owned()
                .expect("same host owned port");
            assert!(ptr::addr_eq(
                ptr::from_ref(borrowed),
                ptr::from_ref(owned.as_ref()),
            ));
            assert!(ptr::addr_eq(
                ptr::from_ref(host.as_ref()),
                ptr::from_ref(owned.as_ref()),
            ));
            owned
        }

        // The caller moves its accepted existing Aux owners and lifetime here.
        // No capacity is invented and no static boot ledger is copied or rebuilt.
        pub(super) fn bind_analytics(
            host: &Arc<Host>,
            executor: &Arc<Executor>,
            aux_gate: Arc<AuxGate>,
            aux_work: Arc<AuxWorkBudget>,
            productive_until: MonotonicInstant,
        ) -> Arc<AnalyticsHost> {
            let transport = assert_same_owner(host);
            let clock: Arc<dyn Clock> = Arc::<FakeClock>::clone(&host.clock);
            let lane: Arc<dyn PostEgressExecutor> = Arc::<Executor>::clone(executor);
            Arc::new(AnalyticsHost::new(
                transport,
                clock,
                aux_gate,
                aux_work,
                productive_until,
                lane,
            ))
        }

        pub(super) fn assert_before_completion(
            host: &Host,
            executor: &Executor,
            expected_bidder_calls: u32,
        ) {
            assert_eq!(
                host.counts(),
                Counts {
                    enrichment: 1,
                    analytics: 0,
                    bidder_calls: expected_bidder_calls,
                },
            );
            assert_eq!(executor.state(), (false, false));
            let responses = host.responses.lock().expect("script response mutex");
            assert!(responses.enrichment.is_none());
            assert!(responses.analytics.is_some());
        }

        // Call only after the native host's successful egress signal. The repeated
        // hook is an exactly-once control, not a second fabricated response event.
        pub(super) fn finish_success(
            response: &mut CompletedResponse,
            host: &Host,
            executor: &Executor,
            expected_bidder_calls: u32,
            clock_at_entry: MonotonicInstant,
        ) {
            assert_before_completion(host, executor, expected_bidder_calls);
            response.finish(CompletionStatus::Success);
            let expected = Counts {
                enrichment: 1,
                analytics: 1,
                bidder_calls: expected_bidder_calls,
            };
            assert_eq!(host.counts(), expected);
            assert_eq!(executor.state(), (true, true));
            assert!(host.responses.lock().unwrap().analytics.is_none());
            response.finish(CompletionStatus::Success);
            assert_eq!(host.counts(), expected);
            assert_eq!(executor.state(), (true, true));
            assert_eq!(host.clock.now_monotonic(), clock_at_entry);
        }

        pub(super) fn finish_without_delivery(
            response: &mut CompletedResponse,
            status: CompletionStatus,
            host: &Host,
            executor: &Executor,
            expected_bidder_calls: u32,
            clock_at_entry: MonotonicInstant,
        ) {
            assert!(!matches!(status, CompletionStatus::Success));
            assert_before_completion(host, executor, expected_bidder_calls);
            response.finish(status);
            assert_before_completion(host, executor, expected_bidder_calls);
            response.finish(CompletionStatus::Success);
            assert_before_completion(host, executor, expected_bidder_calls);
            assert_eq!(host.clock.now_monotonic(), clock_at_entry);
        }

        // Requested layouts, not measured allocation fit. No constructor, Box,
        // future creation or polling occurs in this metadata getter.
        pub(super) const fn layouts() -> [LayoutFact; 6] {
            type Module<F> =
                fn(&'static Host, Role, &'static str, Vec<BidderCall>, MonotonicInstant) -> F;
            type Bidder<F> = fn(&'static Host, Vec<BidderCall>, AuctionDeadline) -> F;

            const fn fact<T>(label: &'static str) -> LayoutFact {
                (label, size_of::<T>(), align_of::<T>())
            }
            const fn module<F>(_function: Module<F>) -> LayoutFact {
                fact::<F>("native_script_module_send_boxed")
            }
            const fn bidder<F>(_function: Bidder<F>) -> LayoutFact {
                fact::<F>("native_script_bidder_send_boxed")
            }

            [
                fact::<Host>("native_script_host_arc_payload"),
                fact::<Executor>("native_script_executor_arc_payload"),
                fact::<BidderCallResult>("native_script_result_slot"),
                fact::<BidderHttpResponse>("native_script_response_inline"),
                module(Host::module_batch),
                bidder(Host::bidder_batch),
            ]
        }
    }

    mod finite_recipients {
        use super::ModulePolicy;
        use super::finite_fixture::{Action, Case, GeneralCorpus, HostMode, direct_config};
        use super::finite_live::{
            NativeBinding, NativeEvidence, install, install_without_analytics_capacity,
        };
        use super::native_script;
        use auctioneer_config_data::modules::GeneralStage;
        use auctioneer_config_data::types::BidderImplementationBinding;
        use auctioneer_core::auction::{
            AnalyticsHost, AuctionFunding, AuctionInput, AuctionResourceProfile, AuctionServices,
            CompletedAuction, CompletedResponse, CompletionStatus, prepare_auction,
        };
        use auctioneer_core::config::AuctioneerAppConfig;
        use auctioneer_core::test_support::bidder_fixture;
        use auctioneer_core::test_support::bidder_fixture::fake_bidder::FakeBidder;
        use auctioneer_exchange::test_support::general_faults::with_failure;
        use auctioneer_exchange::{
            AuctionDeadline, BidderCall, BidderCallResult, BidderFanout, FanoutInternalError,
            resolve_tmax,
        };
        use auctioneer_openrtb::RequestHeaders;
        use auctioneer_openrtb::types::bid_request::BidRequest;
        use auctioneer_openrtb::types::inventory::App;
        use auctioneer_privacy::{
            Component, HostRestrictionSource, HostRestrictions, UnrestrictedHostRestrictions,
            gcl::Gcl, gvl::GvlStore,
        };
        use auctioneer_provider::module_resources::ModuleDemand;
        use auctioneer_provider::{
            Bidder, BidderError, BidderHttpResponse, BidderRegistry, BidderRequestInfo,
            BidderResponse, BidderSettings, ConfiguredEndpoint, DebugBodySchema, EntryPoint,
            OutboundRequestMeta, OutboundRequestSink,
        };
        use auctioneer_runtime::aux_work::AuxWorkBudget;
        use auctioneer_runtime::test_support::alloc_track;
        use auctioneer_runtime::{
            AdmissionGate, AuctionBudget, AuxGate, Clock as _, FakeClock, SeededRng,
        };
        use futures::executor::block_on;
        use futures::future::LocalBoxFuture;
        use serde_json::{json, to_value};
        use std::future::ready;
        use std::mem::{align_of, size_of, take};
        use std::sync::Arc;
        use std::time::Duration;

        struct ConstructionBidder {
            delegate: &'static dyn Bidder,
            clock: Arc<FakeClock>,
            advance: Duration,
            advertised: i64,
            advance_before_receiver: bool,
        }

        impl Bidder for ConstructionBidder {
            fn configured_endpoint<'a>(
                &'a self,
                requested: Option<&'a BidderSettings>,
                base: Option<&'a BidderSettings>,
            ) -> Result<Option<ConfiguredEndpoint<'a>>, BidderError> {
                if self.advance_before_receiver {
                    self.clock.advance(self.advance);
                }
                self.delegate.configured_endpoint(requested, base)
            }

            fn credential_key<'a>(
                &'a self,
                request: &BidRequest,
                info: &'a BidderRequestInfo<'_>,
            ) -> Result<Option<&'a str>, BidderError> {
                self.delegate.credential_key(request, info)
            }

            fn debug_body_schema(&self) -> DebugBodySchema {
                self.delegate.debug_body_schema()
            }

            fn make_requests(
                &self,
                request: &BidRequest,
                info: &BidderRequestInfo<'_>,
                sink: &mut OutboundRequestSink<'_>,
            ) -> Result<(), Vec<BidderError>> {
                assert_eq!(request.tmax, Some(self.advertised));
                if !self.advance_before_receiver {
                    self.clock.advance(self.advance);
                }
                self.delegate.make_requests(request, info, sink)
            }

            fn make_bids(
                &self,
                request: &BidRequest,
                sent: &OutboundRequestMeta,
                response: &BidderHttpResponse,
            ) -> Result<BidderResponse, Vec<BidderError>> {
                self.delegate.make_bids(request, sent, response)
            }
        }

        pub(super) const fn construction_layout() -> (&'static str, usize, usize) {
            (
                "ConstructionBidder",
                size_of::<ConstructionBidder>(),
                align_of::<ConstructionBidder>(),
            )
        }

        fn construction_registry(
            clock: &Arc<FakeClock>,
            advance: Duration,
            advertised: i64,
            advance_before_receiver: bool,
        ) -> BidderRegistry {
            let original = bidder_fixture::registry();
            let mut wrapped = BidderRegistry::new();
            for info in original.infos() {
                let (_, delegate) = original
                    .get(info.name.as_str())
                    .expect("the original registry retains each canonical bidder");
                let implementation = original
                    .implementation(info.name.as_str())
                    .expect("the original registry retains its implementation binding");
                wrapped
                    .register_with_implementation(
                        info,
                        implementation,
                        Box::new(ConstructionBidder {
                            delegate,
                            clock: Arc::clone(clock),
                            advance,
                            advertised,
                            advance_before_receiver,
                        }),
                    )
                    .expect("the original registry names remain unique");
            }
            wrapped
        }

        #[derive(Clone, Copy)]
        enum BoundaryRead {
            Ready,
            DeniedGeneral,
            DeniedEnrichment,
            MissingGeneral,
            MissingEnrichment,
            SlowEnrichment,
            SlowAnalytics,
        }

        struct Fixture {
            profile: AuctionResourceProfile,
            bindings: Vec<BidderImplementationBinding>,
            clock: Arc<FakeClock>,
            rng: SeededRng,
            script: Arc<native_script::Host>,
            executor: Arc<native_script::Executor>,
            aux_gate: Arc<AuxGate>,
            aux_work: Arc<AuxWorkBudget>,
            analytics: Arc<AnalyticsHost>,
            registry: Option<BidderRegistry>,
            mode: HostMode,
            boundary_read: BoundaryRead,
        }

        impl HostRestrictionSource for Fixture {
            fn restrictions(&self, requested: &str, canonical: &str) -> HostRestrictions {
                UnrestrictedHostRestrictions.restrictions(requested, canonical)
            }

            fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
                match (self.boundary_read, component) {
                    (BoundaryRead::MissingGeneral, Component::General(_)) => return None,
                    (BoundaryRead::MissingEnrichment, Component::Rtd(_)) => return None,
                    (BoundaryRead::SlowEnrichment, Component::Rtd(_))
                    | (BoundaryRead::SlowAnalytics, Component::Analytics(_)) => {
                        self.clock.advance(Duration::from_millis(4));
                    }
                    _ => {}
                }
                let mut answer = UnrestrictedHostRestrictions.module_restrictions(component)?;
                if matches!(component, Component::Analytics("fake_analytics_denied")) {
                    answer.allow_ids = false;
                }
                if matches!(
                    (self.boundary_read, component),
                    (BoundaryRead::DeniedGeneral, Component::General(_))
                        | (BoundaryRead::DeniedEnrichment, Component::Rtd(_))
                ) {
                    answer.allow_fetch = false;
                }
                if let HostMode::ConstructionAdvance { enrichment } = self.mode
                    && matches!(component, Component::Rtd("fake_enrichment_recipient"))
                {
                    answer.allow_fetch = enrichment;
                }
                Some(answer)
            }
        }

        fn bidder_results(case: Case) -> Vec<BidderCallResult> {
            let count = if matches!(case, Case::Receiver) { 2 } else { 1 };
            let mut results = Vec::with_capacity(count);
            for _index in 0..count {
                results.push(BidderCallResult {
                    transport_reach: auctioneer_exchange::TransportReach::Reached,
                    result: Ok(BidderHttpResponse::new(200, Vec::new(), serde_json::to_vec(&json!({
                        "id": "fake_module_auction", "cur": "USD", "seatbid": [{"seat": "fake_upstream", "bid": [{
                            "id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64, "adm": "fake_creative",
                            "crid": "fake_creative_id", "w": 300_u32, "h": 250_u32, "mtype": 1_u8
                        }]}]
                    })).unwrap())), elapsed: Duration::ZERO,
                });
            }
            results
        }

        impl Fixture {
            fn new(profile: AuctionResourceProfile, case: Case) -> Self {
                Self::new_with_executor_mode(profile, case, false)
            }

            fn new_with_executor_mode(
                profile: AuctionResourceProfile,
                case: Case,
                deferred: bool,
            ) -> Self {
                Self::new_with_host_window(profile, case, deferred, Duration::from_millis(31))
            }

            fn new_with_host_window(
                profile: AuctionResourceProfile,
                case: Case,
                deferred: bool,
                productive_lifetime: Duration,
            ) -> Self {
                block_on(ready(()));
                let limits = profile.inputs().limits;
                let clock = Arc::new(FakeClock::new(time::OffsetDateTime::UNIX_EPOCH));
                let script = Arc::new(native_script::Host::new(
                    Arc::clone(&clock),
                    limits,
                    bidder_results(case),
                ));
                let executor = Arc::new(if deferred {
                    native_script::Executor::deferred()
                } else {
                    native_script::Executor::new()
                });
                let aux_gate = AuxGate::new(limits.aux_route_permits);
                // One host ledger from the unchanged native tuple, not a fresh
                // per-provider budget or a pool sized to the observed peak.
                let aux_work = Arc::new(AuxWorkBudget::new(limits.aux_route_peak_bytes));
                let productive_until = clock
                    .now_monotonic()
                    .checked_add(productive_lifetime)
                    .unwrap();
                let analytics = native_script::bind_analytics(
                    &script,
                    &executor,
                    Arc::clone(&aux_gate),
                    Arc::clone(&aux_work),
                    productive_until,
                );
                let registry = bidder_fixture::registry();
                Self {
                    profile,
                    bindings: registry
                        .infos()
                        .map(|info| BidderImplementationBinding {
                            bidder: info.name.as_str(),
                            implementation: registry.implementation(info.name.as_str()).unwrap(),
                        })
                        .collect(),
                    clock,
                    rng: SeededRng::new(42),
                    script,
                    executor,
                    aux_gate,
                    aux_work,
                    analytics,
                    registry: None,
                    mode: HostMode::FixedReadyUnrestricted,
                    boundary_read: BoundaryRead::Ready,
                }
            }

            fn services(&self) -> AuctionServices<'_> {
                AuctionServices {
                    resources: &self.profile,
                    product_host: auctioneer_config_data::product_host_default(),
                    product_account: auctioneer_config_data::product_account_default(),
                    bidders: self.registry.as_ref().unwrap_or(bidder_fixture::registry()),
                    bidder_bindings: &self.bindings,
                    fanout: self.script.as_ref(),
                    clock: self.clock.as_ref(),
                    rng: &self.rng,
                    gvl_store: GvlStore::baked(),
                    gcl: Gcl::baked(),
                    restrictions: self,
                    credentials: None,
                    analytics_host: Some(&self.analytics),
                    request_start: self.clock.now_monotonic(),
                    outer_deadline: None,
                    now: self.clock.now(),
                    debug_requested: false,
                    entry_point: EntryPoint::Auction,
                }
            }

            fn run(&self, corpus: GeneralCorpus) -> CompletedResponse {
                self.run_owned(corpus).0
            }

            fn run_owned(
                &self,
                corpus: GeneralCorpus,
            ) -> (CompletedResponse, Arc<AuctionBudget>, Arc<AdmissionGate>) {
                self.run_owned_debug(corpus, false)
            }

            fn run_owned_debug(
                &self,
                corpus: GeneralCorpus,
                debug_requested: bool,
            ) -> (CompletedResponse, Arc<AuctionBudget>, Arc<AdmissionGate>) {
                corpus.admit().unwrap();
                assert_eq!(corpus.host_mode(), self.mode);
                let fence_refusal = matches!(
                    self.mode,
                    HostMode::ConstructionAdvance { enrichment: true }
                );
                let (request, policy) = corpus.into_parts();
                let mut settings = direct_config(policy);
                // These existing inline booleans add no settings heap. Debug
                // warnings retain the existing bookkeeping/Response funding.
                if debug_requested {
                    settings.account_defaults.debug_allow = Some(true);
                }
                let original_request = to_value(&request).unwrap();
                let original_settings = to_value(&settings).unwrap();
                let total = self.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(self.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&self.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                assert_eq!(ledger.in_use(), total);
                let baseline = alloc_track::reset_peak();
                let mut services = self.services();
                services.debug_requested = debug_requested;
                let prepared = prepare_auction(
                    &settings,
                    AuctionInput::Typed {
                        request: &request,
                        headers: RequestHeaders::default(),
                    },
                    services,
                    funding,
                )
                .unwrap();
                let preparation_peak = alloc_track::peak_since(baseline);
                assert_eq!(to_value(&request).unwrap(), original_request);
                assert_eq!(to_value(&settings).unwrap(), original_settings);
                drop(request);
                drop(settings);
                let execution_baseline = alloc_track::reset_peak();
                let completed = block_on(prepared.run()).unwrap();
                assert!(!completed.outcome().is_general_rejected());
                if fence_refusal {
                    assert!(completed.outcome().selected_bid(0).is_none());
                    let [expired] = completed
                        .outcome()
                        .response_material()
                        .prebid_errors
                        .as_slice()
                    else {
                        panic!("the final fence must retain the spent-budget NoBid category");
                    };
                    assert_eq!(expired.code, 12);
                    assert_eq!(expired.message, "tmax expired");
                } else {
                    assert!(completed.outcome().selected_bid(0).is_some());
                }
                let response = completed.into_wire_response().unwrap();
                let peak = preparation_peak
                    .checked_add(alloc_track::peak_since(execution_baseline))
                    .unwrap();
                assert!(peak <= total);
                assert_eq!(ledger.in_use(), total);
                assert_eq!(gate.in_use(), 1);
                assert_eq!(response.response().id, "fake_module_auction");
                if fence_refusal {
                    assert!(response.response().seatbid.is_empty());
                } else {
                    assert!(
                        response
                            .response()
                            .seatbid
                            .iter()
                            .any(|seat| !seat.bid.is_empty())
                    );
                }
                (response, ledger, gate)
            }

            fn peak(&self) -> u64 {
                self.profile
                    .module_resources()
                    .unwrap()
                    .analytics_peak_bytes()
                    .unwrap()
            }
        }

        fn fixture(binding: &NativeBinding<'_>, case: Case) -> (Fixture, GeneralCorpus) {
            let corpus = GeneralCorpus::with_recipients(case).unwrap();
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            (Fixture::new(profile, case), corpus)
        }

        fn admission_limits(binding: &NativeBinding<'_>) {
            use auctioneer_core::auction::AuctionFailureReason;
            use auctioneer_provider::module_settings;
            for enrichment in [false, true] {
                for fits in [false, true] {
                    let case = Case::Processed {
                        writer_first: false,
                        raw: Action::Continue,
                        aggregate: Action::Continue,
                        final_selected: 1,
                    };
                    let (host, corpus) = fixture(binding, case);
                    let (request, mut policy) = corpus.into_parts();
                    policy.analytics.clear();
                    if enrichment {
                        policy.general = Default::default();
                    } else {
                        policy.enrichment.clear();
                    }
                    let mut settings = direct_config(policy);
                    let maximum = if enrichment { 75_i64 } else { 46_i64 } + i64::from(fits);
                    settings.host.resource_limits.max_tmax_ms = Some(maximum);
                    settings.host.resource_limits.default_tmax_ms = Some(maximum);
                    let total = host.profile.derived().auction_charges.total().unwrap();
                    let ledger = Arc::new(AuctionBudget::new(total));
                    let gate =
                        AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                    let funding =
                        AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                            .unwrap();
                    let logs = super::finite_tcf::LogScope::new();
                    let result = prepare_auction(
                        &settings,
                        AuctionInput::Typed {
                            request: &request,
                            headers: RequestHeaders::default(),
                        },
                        host.services(),
                        funding,
                    );
                    if fits {
                        drop(result.expect("one millisecond remains at the effective host cap"));
                    } else {
                        let failure = result.expect_err(
                            "an impossible installed timing policy must refuse at admission",
                        );
                        assert!(matches!(
                            failure.reason(),
                            AuctionFailureReason::Unavailable("module execution is unavailable")
                        ));
                        drop(failure);
                    }
                    assert_eq!(logs.counts().timing_infeasible, usize::from(!fits));
                    assert_eq!(logs.counts().other, 0);
                    assert_eq!(host.script.counts().bidder_calls, 0);
                    assert_eq!(ledger.in_use(), 0);
                    assert_eq!(gate.in_use(), 0);
                }
            }
            let (host, corpus) = fixture(binding, Case::Receiver);
            let (request, mut policy) = corpus.into_parts();
            policy
                .general
                .processed_auction_request
                .push("fake_general_writer".into());
            module_settings::validate_config(&policy).unwrap();
            let settings = direct_config(policy);
            let total = host.profile.derived().auction_charges.total().unwrap();
            let ledger = Arc::new(AuctionBudget::new(total));
            let gate = AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
            let funding =
                AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                    .unwrap();
            let logs = super::finite_tcf::LogScope::new();
            let failure = prepare_auction(
                &settings,
                AuctionInput::Typed {
                    request: &request,
                    headers: RequestHeaders::default(),
                },
                host.services(),
                funding,
            )
            .expect_err("a valid linked selection still needs its larger qualified domain");
            assert!(matches!(
                failure.reason(),
                AuctionFailureReason::Unavailable("module execution is unavailable")
            ));
            assert_eq!(logs.counts().demand_exceeded, 1);
            assert_eq!(logs.counts().other, 0);
            assert_eq!(host.script.counts().bidder_calls, 0);
            drop(failure);
            assert_eq!(ledger.in_use(), 0);
            assert_eq!(gate.in_use(), 0);
        }

        struct WithoutModuleTransport;

        fn forbid_admission_factories(policy: ModulePolicy) -> ModulePolicy {
            let mut document = to_value(policy).unwrap();
            for (role, field) in [
                ("general_settings", "forbid_factory"),
                ("enrichment_settings", "forbid_construction"),
                ("analytics_settings", "forbid_construction"),
            ] {
                if let Some(entries) = document
                    .get_mut(role)
                    .and_then(serde_json::Value::as_object_mut)
                {
                    for entry in entries.values_mut() {
                        entry["settings"][field] = json!(true);
                    }
                }
            }
            // Only existing inline booleans change false->true: no extra owner,
            // list, string storage or qualified-domain widening is introduced.
            serde_json::from_value(document).unwrap()
        }

        impl BidderFanout for WithoutModuleTransport {
            fn send_all<'host, 'task>(
                &'host self,
                _calls: Vec<BidderCall>,
                _deadline: AuctionDeadline,
            ) -> LocalBoxFuture<'task, Result<Vec<BidderCallResult>, FanoutInternalError>>
            where
                'host: 'task,
                Self: 'task,
            {
                panic!("admission must refuse before bidder transport")
            }
        }

        fn host_capability_admission(binding: &NativeBinding<'_>) {
            use auctioneer_core::auction::AuctionFailureReason;

            for row in 0_usize..5 {
                let corpus = GeneralCorpus::with_recipients(Case::Receiver).unwrap();
                let profile = if row == 3 {
                    install_without_analytics_capacity(&corpus, NativeEvidence::Reviewed(binding))
                } else {
                    install(&corpus, NativeEvidence::Reviewed(binding))
                }
                .unwrap();
                let host = Fixture::new(profile, Case::Receiver);
                let other_clock = FakeClock::new(time::OffsetDateTime::UNIX_EPOCH);
                let (request, policy) = corpus.into_parts();
                let settings = direct_config(forbid_admission_factories(policy));
                let demand = ModuleDemand::measure(settings.modules.as_deref().unwrap()).unwrap();
                host.profile
                    .module_resources()
                    .unwrap()
                    .admit_demand(&demand)
                    .unwrap();
                let total = host.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                let mut services = host.services();
                match row {
                    1 => services.fanout = &WithoutModuleTransport,
                    2 => services.analytics_host = None,
                    4 => services.clock = &other_clock,
                    0 | 3 => {}
                    _ => panic!("unknown host-admission fixture row"),
                }
                let logs = super::finite_tcf::LogScope::new();
                let result = prepare_auction(
                    &settings,
                    AuctionInput::Typed {
                        request: &request,
                        headers: RequestHeaders::default(),
                    },
                    services,
                    funding,
                );
                if row == 0 {
                    drop(result.expect("the otherwise identical complete host must prepare"));
                } else {
                    let failure =
                        result.expect_err("exactly one missing host fact must refuse preparation");
                    assert!(matches!(
                        failure.reason(),
                        AuctionFailureReason::Unavailable("module execution is unavailable")
                    ));
                    drop(failure);
                }
                let expected = [
                    usize::from(row == 1),
                    usize::from(row == 2),
                    usize::from(row == 3),
                    usize::from(row == 4),
                ];
                assert_eq!(
                    logs.counts().host_admission,
                    expected,
                    "host admission row {row}"
                );
                assert_eq!(logs.counts().other, 0);
                assert_eq!(
                    host.script.counts(),
                    native_script::Counts {
                        enrichment: 0,
                        analytics: 0,
                        bidder_calls: 0
                    }
                );
                assert_eq!(host.executor.state(), (false, false));
                assert_eq!(ledger.in_use(), 0);
                assert_eq!(gate.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
                assert_eq!(host.aux_work.in_use(), 0);
            }
        }

        fn construction_pair(binding: &NativeBinding<'_>) {
            // Execute the unchanged non-invoked positive before the intended fence RED.
            for enrichment in [false, true] {
                let mode = HostMode::ConstructionAdvance { enrichment };
                let corpus = GeneralCorpus::with_recipients(Case::Receiver)
                    .unwrap()
                    .with_mode(mode);
                let timing = corpus.policy().request_timing.unwrap();
                let advance = super::finite_fixture::construction_advance(corpus.policy()).unwrap();
                assert!(advance <= binding.execution.maximum_sync_duration);
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let mut host = Fixture::new(profile, Case::Receiver);
                let start = host.clock.now_monotonic();
                let original = resolve_tmax(None, host.services().product_host, start).unwrap();
                let advertised = if enrichment {
                    original
                        .bidder_visible_tmax_ms
                        .checked_sub(u32::try_from(timing.construction_allowance_ms).unwrap())
                        .unwrap()
                } else {
                    original.bidder_visible_tmax_ms
                };
                host.registry = Some(construction_registry(
                    &host.clock,
                    advance,
                    i64::from(advertised),
                    false,
                ));
                host.mode = mode;
                let logs = super::finite_tcf::LogScope::new();
                let (mut response, ledger, gate) = host.run_owned_debug(corpus, true);
                assert_eq!(logs.counts().construction_exceeded, usize::from(enrichment));
                let wire = to_value(response.response()).unwrap();
                let debug_warnings = wire["ext"]["warnings"]
                    .as_object()
                    .into_iter()
                    .flat_map(|warnings| warnings.values())
                    .filter_map(serde_json::Value::as_array)
                    .flatten()
                    .filter(|warning| warning["code"] == json!(10003_u32))
                    .count();
                assert_eq!(debug_warnings, if enrichment { 0 } else { 2 });
                if enrichment {
                    assert!(
                        wire["ext"]["debug"].is_null(),
                        "unsent calls cannot escape as debug rows"
                    );
                } else {
                    assert!(
                        wire["ext"]["debug"].is_object(),
                        "the paired real-dispatch case keeps debug enabled"
                    );
                }
                let elapsed = advance.checked_mul(2).unwrap();
                assert_eq!(
                    host.clock.now_monotonic(),
                    start.checked_add(elapsed).unwrap()
                );
                assert!(host.clock.now_monotonic() < original.deadline.deadline_at);
                let expected = native_script::Counts {
                    enrichment: u32::from(enrichment),
                    analytics: 0,
                    bidder_calls: if enrichment { 0 } else { 2 },
                };
                assert_eq!(host.script.counts(), expected);
                response.finish(CompletionStatus::Success);
                assert_eq!(host.script.counts(), expected);
                response.finish(CompletionStatus::Success);
                assert_eq!(host.script.counts(), expected);
                assert_eq!(host.executor.state(), (false, false));
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
                drop(response);
                assert_eq!(ledger.in_use(), 0);
                assert_eq!(gate.in_use(), 0);
                drop(host);
            }
        }

        fn timing_and_role_boundaries() {
            // Each row is a subset of the admitted processed corpus: no new
            // owner/settings/list/string storage. tmax occupies its existing
            // inline field; the request's nodes/bytes are checked below. The
            // native script's actual layouts include its fixed timing controls.
            let processed = Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Continue,
                final_selected: 1,
            };
            let mut checked_warning_rows = 0_usize;
            for (read, general, enrichment, tmax, late, expected_tmax, sends, bidders) in [
                (
                    BoundaryRead::Ready,
                    false,
                    true,
                    40,
                    None,
                    Some(b"\"tmax\":40".as_slice()),
                    0,
                    2,
                ),
                (
                    BoundaryRead::MissingEnrichment,
                    false,
                    true,
                    100,
                    None,
                    Some(b"\"tmax\":100".as_slice()),
                    0,
                    2,
                ),
                (
                    BoundaryRead::SlowEnrichment,
                    false,
                    true,
                    100,
                    None,
                    Some(b"\"tmax\":100".as_slice()),
                    0,
                    2,
                ),
                (
                    BoundaryRead::Ready,
                    true,
                    true,
                    40,
                    None,
                    Some(b"\"tmax\":40".as_slice()),
                    0,
                    2,
                ),
                (
                    BoundaryRead::SlowAnalytics,
                    true,
                    false,
                    100,
                    None,
                    Some(b"\"tmax\":100".as_slice()),
                    0,
                    2,
                ),
                (
                    BoundaryRead::Ready,
                    false,
                    true,
                    100,
                    None,
                    Some(b"\"tmax\":71".as_slice()),
                    1,
                    2,
                ),
                (
                    BoundaryRead::Ready,
                    false,
                    true,
                    100,
                    Some(0),
                    Some(b"\"tmax\":46".as_slice()),
                    1,
                    2,
                ),
                (
                    BoundaryRead::Ready,
                    false,
                    true,
                    100,
                    Some(1),
                    Some(b"\"tmax\":45".as_slice()),
                    1,
                    2,
                ),
                (
                    BoundaryRead::Ready,
                    false,
                    true,
                    100,
                    Some(29),
                    Some(b"\"tmax\":17".as_slice()),
                    1,
                    2,
                ),
                (BoundaryRead::Ready, false, true, 100, Some(30), None, 1, 0),
                (BoundaryRead::Ready, false, true, 100, Some(75), None, 1, 0),
            ] {
                let mut binding = super::finite_live::reviewed_binding();
                binding.execution.maximum_sync_duration = Duration::from_millis(3);
                let corpus = GeneralCorpus::with_recipients(processed).unwrap();
                corpus.admit().unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(&binding)).unwrap();
                let mut host = Fixture::new(profile, Case::Receiver);
                host.boundary_read = read;
                host.script
                    .boundary_case(late.map(Duration::from_millis), expected_tmax);
                let (mut request, mut policy) = corpus.into_parts();
                request.tmax = Some(tmax);
                policy.general.processed_auction_request.clear();
                policy.general.bidder_request.clear();
                if !general {
                    policy.general.raw_bidder_response.clear();
                    policy.general.all_processed_bid_responses.clear();
                    policy.general.auction_response.clear();
                    policy.general_settings = None;
                }
                if !enrichment {
                    policy.enrichment.clear();
                }
                // Only this row needs the analytics host read. Every other row
                // checks enrichment independently of post-egress scheduling.
                if !matches!(read, BoundaryRead::SlowAnalytics) {
                    policy.analytics.clear();
                }
                let settings = direct_config(policy);
                let total = host.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                let original = to_value(&request).unwrap();
                let timing_logs = super::finite_tcf::LogScope::new();
                let prepared = prepare_auction(
                    &settings,
                    AuctionInput::Typed {
                        request: &request,
                        headers: RequestHeaders::default(),
                    },
                    host.services(),
                    funding,
                )
                .unwrap();
                let completed = block_on(prepared.run())
                    .expect("a recipient-local refusal is not an Internal error");
                assert!(!completed.outcome().is_general_rejected());
                assert_eq!(completed.outcome().selected_bid(0).is_some(), bidders != 0);
                assert_eq!(
                    timing_logs.counts().enrichment_window,
                    [usize::from(late == Some(30)), 0]
                );
                assert_eq!(
                    timing_logs.counts().enrichment_host_slow,
                    usize::from(matches!(read, BoundaryRead::SlowEnrichment))
                );
                let expected_warnings: Option<&[&str]> = match (enrichment, tmax, late) {
                    (true, 40, None) => Some(&["enrichment stage unavailable"]),
                    (true, 100, Some(0)) => Some(&[
                        "enrichment module contribution discarded",
                        "enrichment stage unavailable",
                    ]),
                    (true, 100, Some(30)) => Some(&[
                        "enrichment module contribution discarded",
                        "enrichment stage unavailable",
                        "enrichment bidder window unavailable",
                    ]),
                    _ => None,
                };
                if let Some(expected) = expected_warnings {
                    checked_warning_rows = checked_warning_rows.checked_add(1).unwrap();
                    let actual: Vec<_> = completed
                        .outcome()
                        .response_material()
                        .prebid_warnings
                        .iter()
                        .map(|warning| (warning.code, warning.message.as_str()))
                        .collect();
                    let expected: Vec<_> = expected
                        .iter()
                        .map(|message| (10999_u32, *message))
                        .collect();
                    assert_eq!(actual, expected);
                }
                assert_eq!(
                    host.script.counts(),
                    native_script::Counts {
                        enrichment: sends,
                        analytics: 0,
                        bidder_calls: bidders,
                    }
                );
                let mut response = completed.into_wire_response().unwrap();
                assert_eq!(
                    to_value(response.response()).unwrap()["ext"]["tmaxrequest"],
                    json!(tmax)
                );
                assert_eq!(to_value(&request).unwrap(), original);
                assert_eq!(ledger.in_use(), total);
                response.finish(CompletionStatus::Error);
                drop(response);
                assert_eq!(ledger.in_use(), 0);
                assert_eq!(gate.in_use(), 0);
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
            }
            assert_eq!(checked_warning_rows, 4);
        }

        fn run_subset(
            host: &Fixture,
            request: &BidRequest,
            config: &AuctioneerAppConfig,
            failure: Option<(GeneralStage, Option<usize>)>,
        ) -> (CompletedAuction, Arc<AuctionBudget>, Arc<AdmissionGate>) {
            let demand = ModuleDemand::measure(config.modules.as_deref().unwrap()).unwrap();
            host.profile
                .module_resources()
                .unwrap()
                .admit_demand(&demand)
                .unwrap();
            let total = host.profile.derived().auction_charges.total().unwrap();
            let ledger = Arc::new(AuctionBudget::new(total));
            let gate = AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
            let funding =
                AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                    .unwrap();
            let prepared = prepare_auction(
                config,
                AuctionInput::Typed {
                    request,
                    headers: RequestHeaders::default(),
                },
                host.services(),
                funding,
            )
            .unwrap();
            let completed = match failure {
                Some((stage, receiver)) => block_on(with_failure(stage, receiver, prepared.run())),
                None => block_on(prepared.run()),
            }
            .unwrap();
            (completed, ledger, gate)
        }

        fn unsent_responses_do_not_invoke_raw_hooks(binding: &NativeBinding<'_>) {
            use auctioneer_exchange::{FanoutError, TransportReach};
            for empty_response in [false, true] {
                let case = Case::Processed {
                    writer_first: false,
                    raw: Action::Exclude,
                    aggregate: Action::Continue,
                    final_selected: 1,
                };
                let corpus = GeneralCorpus::new(case).unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let host = Fixture::new(profile, Case::Receiver);
                host.script.boundary_case(None, None);
                let mut replies = bidder_results(Case::Receiver);
                replies[1].transport_reach = TransportReach::NotReached;
                replies[1].result = Err(FanoutError::Preflight);
                if empty_response {
                    replies[0].result = Ok(BidderHttpResponse::new(
                        200,
                        Vec::new(),
                        serde_json::to_vec(&json!({"id": "fake_module_auction", "seatbid": []}))
                            .unwrap(),
                    ));
                }
                host.script.replace_bidder_responses(replies);
                let (request, mut policy) = corpus.into_parts();
                policy.general.processed_auction_request = vec!["fake_general_writer".into()];
                policy.general.all_processed_bid_responses.clear();
                policy.general.auction_response.clear();
                let config = direct_config(policy);
                let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
                let answered = &completed.outcome().bidders()
                    [&auctioneer_provider::BidderName::new("fake_aaa")];
                let unsent = &completed.outcome().bidders()
                    [&auctioneer_provider::BidderName::new("fake_alias")];
                assert!(
                    answered.bids.is_empty(),
                    "the reached raw hook must perform exclusion"
                );
                assert_eq!(answered.warnings.len(), usize::from(empty_response));
                assert!(
                    unsent.warnings.is_empty(),
                    "the unsent empty candidate set is never observed"
                );
                assert_eq!(host.script.counts().bidder_calls, 2);
                drop(completed);
                assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
            }
        }

        fn rejected_receivers_do_not_consume_a_nonexistent_dispatch_window(
            binding: &NativeBinding<'_>,
        ) {
            let mode = HostMode::ConstructionAdvance { enrichment: true };
            let corpus = GeneralCorpus::with_recipients(Case::Receiver)
                .unwrap()
                .with_mode(mode);
            let allowance_ms = corpus
                .policy()
                .request_timing
                .unwrap()
                .construction_allowance_ms;
            let advance =
                Duration::from_millis(allowance_ms.checked_div(2).unwrap().checked_add(1).unwrap());
            assert!(
                advance <= super::finite_fixture::construction_advance(corpus.policy()).unwrap()
            );
            assert!(advance <= binding.execution.maximum_sync_duration);
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let mut host = Fixture::new(profile, Case::Receiver);
            host.mode = mode;
            // Endpoint configuration precedes General rejection; rejected
            // receivers never reach the later make_requests decorator.
            host.registry = Some(construction_registry(&host.clock, advance, 71, true));
            host.script.boundary_case(None, None);
            let (mut request, mut policy) = corpus.into_parts();
            request.tmax = Some(100);
            policy.analytics.clear();
            policy
                .general_settings
                .as_mut()
                .unwrap()
                .fake_general_receiver_writer
                .as_mut()
                .unwrap()
                .settings
                .receiver_action = Some("reject".into());
            let config = direct_config(policy);
            let start = host.clock.now_monotonic();
            let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
            assert!(
                host.clock
                    .now_monotonic()
                    .checked_duration_since(start)
                    .unwrap()
                    > Duration::from_millis(29)
            );
            assert!(
                host.clock.now_monotonic() < start.checked_add(Duration::from_millis(100)).unwrap()
            );
            assert_eq!(host.script.counts().enrichment, 1);
            assert_eq!(host.script.counts().bidder_calls, 0);
            for bundle in completed.outcome().bidders().values() {
                assert!(!bundle.dispatched);
                assert!(
                    bundle.errors.is_empty(),
                    "policy rejection is not an upstream timeout"
                );
                assert_eq!(bundle.warnings.len(), 1);
            }
            assert!(
                completed
                    .outcome()
                    .response_material()
                    .prebid_errors
                    .is_empty()
            );
            let response = completed.into_wire_response().unwrap();
            assert_eq!(to_value(response.response()).unwrap()["nbr"], json!(2));
            drop(response);
            assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
        }

        fn mixed_policy_rejection_is_not_a_sibling_construction_timeout(
            binding: &NativeBinding<'_>,
        ) {
            let mode = HostMode::ConstructionAdvance { enrichment: true };
            let corpus = GeneralCorpus::with_recipients(Case::Receiver)
                .unwrap()
                .with_mode(mode);
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let mut host = Fixture::new(profile, Case::Receiver);
            host.mode = mode;
            host.registry = Some(construction_registry(
                &host.clock,
                Duration::from_millis(15),
                71,
                true,
            ));
            host.script.boundary_case(None, None);
            let (mut request, mut policy) = corpus.into_parts();
            request.tmax = Some(100);
            request.ext = Some(
                serde_json::from_value(json!({"prebid": {"returnallbidstatus": true}})).unwrap(),
            );
            policy.analytics.clear();
            let writer = &mut policy
                .general_settings
                .as_mut()
                .unwrap()
                .fake_general_receiver_writer
                .as_mut()
                .unwrap()
                .settings;
            writer.receiver_action = Some("reject".into());
            writer.receiver_when = Some("first_original_receiver".into());
            let config = direct_config(policy);
            let started = host.clock.now_monotonic();
            let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
            assert_eq!(
                host.clock
                    .now_monotonic()
                    .checked_duration_since(started)
                    .unwrap(),
                Duration::from_millis(30)
            );
            assert_eq!(
                host.script.counts(),
                native_script::Counts {
                    enrichment: 1,
                    analytics: 0,
                    bidder_calls: 0
                }
            );
            let bundles = completed.outcome().bidders();
            assert!(
                bundles["fake_aaa"].errors.is_empty(),
                "a rejected receiver is not its sibling's timeout"
            );
            assert_eq!(
                bundles["fake_aaa"]
                    .warnings
                    .iter()
                    .map(|entry| entry.message.as_str())
                    .collect::<Vec<_>>(),
                ["general policy rejected receiver"]
            );
            assert_eq!(
                bundles["fake_alias"]
                    .errors
                    .iter()
                    .map(|entry| entry.message.as_str())
                    .collect::<Vec<_>>(),
                ["timeout"]
            );
            let material = completed.outcome().response_material();
            assert!(!material.seatnonbid.contains_key("fake_aaa"));
            assert_eq!(material.seatnonbid["fake_alias"].len(), 1);
            assert_eq!(material.seatnonbid["fake_alias"][0].statuscode, 101);
            assert_eq!(
                material
                    .prebid_errors
                    .iter()
                    .map(|entry| entry.message.as_str())
                    .collect::<Vec<_>>(),
                ["tmax expired"]
            );
            drop(completed);
            assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
        }

        fn early_analytics_configuration(policy: &mut ModulePolicy, rejected: bool) {
            use auctioneer_provider::module_settings::analytics::fake_analytics_denied as denied;
            policy.enrichment.clear();
            policy.general.processed_auction_request = vec!["fake_general_reader".into()];
            policy.general.raw_bidder_response.clear();
            policy.general.all_processed_bid_responses.clear();
            policy.general.auction_response.clear();
            let general = policy.general_settings.as_mut().unwrap();
            general.fake_general_writer = None;
            let reader = &mut general.fake_general_reader.as_mut().unwrap().settings;
            reader.processed_action = Some("reject".into());
            reader.processed_index = None;
            reader.processed_when = Some(
                if rejected {
                    "present_user_id"
                } else {
                    "absent_user_id"
                }
                .into(),
            );
            policy.analytics.push("fake_analytics_denied".into());
            policy
                .analytics_settings
                .as_mut()
                .unwrap()
                .fake_analytics_denied = Some(denied::Entry {
                settings: denied::Settings {
                    endpoint: Some(super::ANALYTICS_ENDPOINT.into()),
                    forbid_construction: Some(true),
                },
            });
            if !rejected {
                let timing = policy.request_timing.as_mut().unwrap();
                timing.minimum_bidder_window_ms = 1;
                timing.construction_allowance_ms = 1;
            }
        }

        fn analytics_after_early_outcomes_retains_general_read_isolation(
            binding: &NativeBinding<'_>,
        ) {
            for rejected in [true, false] {
                let mode = HostMode::ConstructionAdvance { enrichment: false };
                let corpus = GeneralCorpus::with_recipients(Case::Processed {
                    writer_first: false,
                    raw: Action::Continue,
                    aggregate: Action::Continue,
                    final_selected: 1,
                })
                .unwrap()
                .with_mode(mode);
                let profile = super::finite_live::install_two_analytics(
                    &corpus,
                    NativeEvidence::Reviewed(binding),
                )
                .unwrap();
                // Existing analytics lifetime plus this row's original 20-ms
                // auction, not a refreshed auction deadline or a default reserve.
                let mut host = Fixture::new_with_host_window(
                    profile,
                    Case::Receiver,
                    true,
                    Duration::from_millis(20)
                        .checked_add(Duration::from_millis(31))
                        .unwrap(),
                );
                host.mode = mode;
                host.script.boundary_case(None, None);
                host.script.expect_early_analytics(rejected);
                if !rejected {
                    host.registry = Some(construction_registry(
                        &host.clock,
                        Duration::from_millis(10),
                        20,
                        false,
                    ));
                }
                let denied = host
                    .module_restrictions(Component::Analytics("fake_analytics_denied"))
                    .unwrap();
                assert!(denied.allow_fetch);
                assert!(!denied.allow_ids);
                assert!(
                    host.module_restrictions(Component::Analytics("fake_analytics_recipient"))
                        .unwrap()
                        .allow_ids
                );
                let (mut request, mut policy) = corpus.into_parts();
                request.tmax = Some(if rejected { 100 } else { 20 });
                early_analytics_configuration(&mut policy, rejected);
                assert_eq!(policy.analytics.len(), 2);
                let config = direct_config(policy);
                let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
                assert_eq!(completed.outcome().is_general_rejected(), rejected);
                assert_eq!(
                    host.script.counts(),
                    native_script::Counts {
                        enrichment: 0,
                        analytics: 0,
                        bidder_calls: 0
                    }
                );
                assert_eq!(host.executor.state(), (false, false));
                let mut response = completed.into_wire_response().unwrap();
                response.finish(CompletionStatus::Success);
                response.finish(CompletionStatus::Success);
                assert_eq!(host.executor.state(), (true, false));
                assert_eq!(host.script.counts().analytics, 0);
                drop(response);
                assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
                assert_eq!(host.aux_gate.in_use(), 1);
                assert!(host.aux_work.in_use() > 0);
                host.executor.run_deferred(&host.script, false);
                assert_eq!(host.executor.state(), (true, true));
                assert_eq!(host.script.counts().analytics, 1);
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
            }
        }

        fn transport_reach_controls_retained_general_state(binding: &NativeBinding<'_>) {
            use auctioneer_exchange::{FanoutError, TransportReach};
            let case = Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Exclude,
                final_selected: 1,
            };
            for row in 0_u8..3 {
                let corpus = GeneralCorpus::new(case).unwrap();
                corpus.admit().unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let mut host = Fixture::new(profile, Case::Receiver);
                host.script.boundary_case(None, None);
                let mut registry = BidderRegistry::new();
                for info in bidder_fixture::registry().infos() {
                    let coverage = match (row, info.name.as_str()) {
                        (1, "fake_aaa") => Some(vec![vec!["fake_imp"], vec!["fake_imp"]]),
                        (1, "fake_bbb") | (2, "fake_aaa") => Some(Vec::new()),
                        _ => None,
                    };
                    registry
                        .register_with_implementation(
                            info,
                            "fake_protocol",
                            Box::new(FakeBidder {
                                request_coverage: coverage,
                                ..FakeBidder::default()
                            }),
                        )
                        .unwrap();
                }
                host.registry = Some(registry);
                let mut replies = bidder_results(Case::Receiver);
                if row == 2 {
                    replies.truncate(1);
                } else {
                    replies[1].transport_reach = TransportReach::NotReached;
                    replies[1].result = Err(FanoutError::Preflight);
                }
                host.script.replace_bidder_responses(replies);
                let (request, mut policy) = corpus.into_parts();
                policy.general.processed_auction_request = vec!["fake_general_writer".into()];
                policy.general.raw_bidder_response.clear();
                policy.general.auction_response.clear();
                let writer = &mut policy
                    .general_settings
                    .as_mut()
                    .unwrap()
                    .fake_general_writer
                    .as_mut()
                    .unwrap()
                    .settings;
                writer.aggregate_action = Some("states".into());
                writer.aggregate_index = Some(if row == 2 { 2 } else { 1 });
                // Same two requested identities and lengths; use the second
                // existing synthetic owner to vary zero/split calls independently.
                let mut config = direct_config(policy);
                *config
                    .host
                    .aliases
                    .as_mut()
                    .unwrap()
                    .get_mut("fake_alias")
                    .unwrap() = "fake_bbb".into();
                let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
                assert!(
                    completed.outcome().selected_bid(0).is_none(),
                    "row {row}: aggregate must execute its exclusion"
                );
                assert!(
                    completed
                        .outcome()
                        .response_material()
                        .prebid_warnings
                        .is_empty(),
                    "row {row}: state mismatch must not be hidden as a callback warning"
                );
                assert!(
                    completed
                        .outcome()
                        .bidders()
                        .values()
                        .all(|bundle| bundle.warnings.is_empty())
                );
                assert_eq!(
                    host.script.counts().bidder_calls,
                    if row == 2 { 1 } else { 2 }
                );
                drop(completed);
                assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
            }
        }

        fn denied_general_preserves_late_bidder_dispatch(binding: &NativeBinding<'_>) {
            // Reuse the admitted receiver-stage corpus and its existing
            // construction-wrapper storage, rather than extending a processed-only domain.
            let corpus = GeneralCorpus::with_recipients(Case::Receiver)
                .unwrap()
                .with_mode(HostMode::ConstructionAdvance { enrichment: false });
            corpus.admit().unwrap();
            let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
            let mut host = Fixture::new(profile, Case::Receiver);
            host.boundary_read = BoundaryRead::DeniedGeneral;
            host.script.boundary_case(None, Some(b"\"tmax\":100"));
            let original = bidder_fixture::registry();
            let mut registry = BidderRegistry::new();
            for info in original.infos() {
                let (_, delegate) = original.get(info.name.as_str()).unwrap();
                registry
                    .register_with_implementation(
                        info,
                        "fake_protocol",
                        Box::new(ConstructionBidder {
                            delegate,
                            clock: Arc::clone(&host.clock),
                            advance: if info.name == "fake_aaa" {
                                Duration::from_millis(75)
                            } else {
                                Duration::ZERO
                            },
                            advertised: 100,
                            advance_before_receiver: false,
                        }),
                    )
                    .unwrap();
            }
            host.registry = Some(registry);
            let (mut request, mut policy) = corpus.into_parts();
            request.tmax = Some(100);
            policy.enrichment.clear();
            policy.analytics.clear();
            policy
                .general_settings
                .as_mut()
                .unwrap()
                .fake_general_receiver_writer
                .as_mut()
                .unwrap()
                .settings
                .forbid_factory = Some(true);
            let mut config = direct_config(policy);
            *config
                .host
                .aliases
                .as_mut()
                .unwrap()
                .get_mut("fake_alias")
                .unwrap() = "fake_bbb".into();
            let start = host.clock.now_monotonic();
            let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
            assert_eq!(
                host.clock.now_monotonic().checked_duration_since(start),
                Some(Duration::from_millis(75))
            );
            assert_eq!(host.script.counts().bidder_calls, 2);
            assert!(
                completed
                    .outcome()
                    .bidders()
                    .values()
                    .all(|bundle| bundle.dispatched
                        && bundle.bids.len() == 1
                        && bundle.warnings.is_empty())
            );
            drop(completed);
            assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
        }

        fn response_engine_failure_discards_browser_auctions(binding: &NativeBinding<'_>) {
            let case = Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Continue,
                final_selected: 1,
            };
            for failure in [
                None,
                Some((GeneralStage::RawBidderResponse, Some(0))),
                Some((GeneralStage::AllProcessedBidResponses, None)),
            ] {
                let corpus = GeneralCorpus::new(case).unwrap();
                corpus.admit().unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let host = Fixture::new(profile, Case::Receiver);
                host.script.boundary_case(None, None);
                let replies = (0..2).map(|_| BidderCallResult {
                    transport_reach: auctioneer_exchange::TransportReach::Reached,
                    result: Ok(BidderHttpResponse::new(200, Vec::new(), serde_json::to_vec(&json!({
                        "id": "fake_module_auction", "cur": "USD",
                        "ext": {"auctionconfigs": [{"impid": "fake_imp", "config": {"fake_config": true}}]},
                        "seatbid": [{"seat": "fake_upstream", "bid": [{"id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64, "adm": "fake_creative", "crid": "fake_creative_id", "w": 300_u32, "h": 250_u32, "mtype": 1_u8}]}]
                    })).unwrap())), elapsed: Duration::ZERO,
                }).collect();
                host.script.replace_bidder_responses(replies);
                let (request, mut policy) = corpus.into_parts();
                policy.general.processed_auction_request.clear();
                policy.general.auction_response.clear();
                let config = direct_config(policy);
                let logs = super::finite_tcf::LogScope::new();
                let (completed, ledger, gate) = run_subset(&host, &request, &config, failure);
                assert_eq!(
                    logs.counts().general_engine,
                    [
                        0,
                        0,
                        usize::from(matches!(
                            failure,
                            Some((GeneralStage::RawBidderResponse, Some(0)))
                        )),
                        usize::from(matches!(
                            failure,
                            Some((GeneralStage::AllProcessedBidResponses, None))
                        )),
                        0,
                    ]
                );
                for name in ["fake_aaa", "fake_alias"] {
                    let rejected = matches!(
                        failure,
                        Some((GeneralStage::AllProcessedBidResponses, None))
                    ) || (name == "fake_aaa"
                        && matches!(failure, Some((GeneralStage::RawBidderResponse, Some(0)))));
                    let bundle = &completed.outcome().bidders()[name];
                    assert_eq!(bundle.bids.len(), usize::from(!rejected));
                    assert_eq!(
                        bundle.browser_auctions.is_some(),
                        !rejected,
                        "{name}: {failure:?}"
                    );
                }
                assert_eq!(host.script.counts().bidder_calls, 2);
                drop(completed);
                assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
            }
        }

        fn inapplicable_enrichment_makes_no_call(binding: &NativeBinding<'_>) {
            let case = Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Continue,
                final_selected: 1,
            };
            for no_live in [true, false] {
                let corpus = GeneralCorpus::with_recipients(case).unwrap();
                corpus.admit().unwrap();
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let mut host = Fixture::new(profile, Case::Receiver);
                host.script.boundary_case(None, Some(b"\"tmax\":100"));
                let (mut request, mut policy) = corpus.into_parts();
                request.tmax = Some(100);
                policy.analytics.clear();
                policy.general.raw_bidder_response.clear();
                policy.general.all_processed_bid_responses.clear();
                policy.general.auction_response.clear();
                policy
                    .enrichment_settings
                    .as_mut()
                    .unwrap()
                    .fake_enrichment_recipient
                    .as_mut()
                    .unwrap()
                    .settings
                    .forbid_construction = Some(true);
                if no_live {
                    let writer = &mut policy
                        .general_settings
                        .as_mut()
                        .unwrap()
                        .fake_general_writer
                        .as_mut()
                        .unwrap()
                        .settings;
                    writer.processed_action = Some("exclude".into());
                    writer.processed_index = Some(1);
                } else {
                    let site = request.site.take().unwrap();
                    request.app = Some(App {
                        id: Some("fake_app".into()),
                        publisher: site.publisher,
                        ..App::default()
                    });
                    policy.general.processed_auction_request.clear();
                    policy.general_settings = None;
                    let mut registry = BidderRegistry::new();
                    for info in bidder_fixture::registry().infos() {
                        let mut app_info = info.clone();
                        // Move the same capability vector; no added population.
                        app_info.capabilities.app = take(&mut app_info.capabilities.site);
                        registry
                            .register_with_implementation(
                                Box::leak(Box::new(app_info)),
                                "fake_protocol",
                                Box::<FakeBidder>::default(),
                            )
                            .unwrap();
                    }
                    host.registry = Some(registry);
                }
                let before = to_value(&request).unwrap();
                let config = direct_config(policy);
                let (completed, ledger, gate) = run_subset(&host, &request, &config, None);
                assert_eq!(
                    host.script.counts(),
                    native_script::Counts {
                        enrichment: 0,
                        analytics: 0,
                        bidder_calls: if no_live { 0 } else { 2 }
                    }
                );
                assert_eq!(completed.outcome().selected_bid(0).is_some(), !no_live);
                let response = completed.into_wire_response().unwrap();
                assert_eq!(
                    to_value(response.response()).unwrap()["ext"]["tmaxrequest"],
                    json!(100)
                );
                assert_eq!(to_value(&request).unwrap(), before);
                drop(response);
                assert_eq!((ledger.in_use(), gate.in_use()), (0, 0));
            }
        }

        fn response_metadata_siblings(binding: &NativeBinding<'_>) {
            let case = Case::Processed {
                writer_first: false,
                raw: Action::Continue,
                aggregate: Action::Continue,
                final_selected: 1,
            };
            for stage in ["raw", "aggregate", "final", "none", "denied"] {
                for malformed in [false, true] {
                    let corpus = GeneralCorpus::with_recipients(case).unwrap();
                    corpus.admit().unwrap();
                    let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                    let mut host = Fixture::new(profile, Case::Receiver);
                    if stage == "denied" {
                        host.boundary_read = BoundaryRead::DeniedGeneral;
                    }
                    let logs = super::finite_tcf::LogScope::new();
                    host.script.boundary_case(None, None);
                    let mut replies = Vec::new();
                    for invalid_receiver in [true, false] {
                        let mut bid = json!({
                            "id": "fake_bid", "impid": "fake_imp", "price": 1.5_f64,
                            "adm": "fake_creative", "crid": "fake_creative_id",
                            "w": 300_u32, "h": 250_u32, "mtype": 1_u8
                        });
                        let sibling = bid.clone();
                        if invalid_receiver {
                            // Optional null is absent; a wrong type rejects only
                            // this bid. Neither changes a sibling's attribution.
                            if malformed {
                                bid["attr"] = json!("fake_wrong_type");
                            } else {
                                bid["cat"] = json!(null);
                            }
                        }
                        let mut bids = vec![bid];
                        if invalid_receiver {
                            if malformed {
                                bids.push(bids[0].clone());
                            }
                            bids.push(sibling);
                        }
                        replies.push(BidderCallResult {
                            transport_reach: auctioneer_exchange::TransportReach::Reached,
                            result: Ok(BidderHttpResponse::new(
                                200,
                                Vec::new(),
                                serde_json::to_vec(
                                    &json!({"id": "fake_module_auction", "cur": "USD",
                                    "seatbid": [{"seat": "fake_upstream", "bid": bids}]}),
                                )
                                .unwrap(),
                            )),
                            elapsed: Duration::ZERO,
                        });
                    }
                    host.script.replace_bidder_responses(replies);
                    let (request, mut policy) = corpus.into_parts();
                    policy.enrichment.clear();
                    policy.analytics.clear();
                    policy.general.processed_auction_request.clear();
                    policy.general.bidder_request.clear();
                    if !matches!(stage, "raw" | "denied") {
                        policy.general.raw_bidder_response.clear();
                    }
                    if stage != "aggregate" {
                        policy.general.all_processed_bid_responses.clear();
                    }
                    if stage != "final" {
                        policy.general.auction_response.clear();
                    }
                    let settings = direct_config(policy);
                    let total = host.profile.derived().auction_charges.total().unwrap();
                    let ledger = Arc::new(AuctionBudget::new(total));
                    let gate =
                        AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                    let funding =
                        AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                            .unwrap();
                    let prepared = prepare_auction(
                        &settings,
                        AuctionInput::Typed {
                            request: &request,
                            headers: RequestHeaders::default(),
                        },
                        host.services(),
                        funding,
                    )
                    .unwrap();
                    let mut completed = block_on(prepared.run()).unwrap();
                    assert!(!completed.outcome().is_general_rejected());
                    assert_eq!(host.script.counts().bidder_calls, 2);
                    let bundles = completed.outcome().bidders();
                    let discarded = malformed && !matches!(stage, "none" | "denied");
                    let expected_count = if discarded {
                        1
                    } else {
                        2 + usize::from(malformed)
                    };
                    assert_eq!(bundles["fake_aaa"].bids.len(), expected_count, "{stage}");
                    let diagnostics: Vec<_> = bundles["fake_aaa"]
                        .warnings
                        .iter()
                        .map(|warning| (warning.code, warning.message.as_str()))
                        .collect();
                    let expected: &[(u32, &str)] = if discarded {
                        &[(10999, "general bid metadata invalid")]
                    } else {
                        &[]
                    };
                    assert_eq!(diagnostics, expected, "{stage}");
                    assert!(bundles["fake_alias"].warnings.is_empty());
                    assert_eq!(logs.counts().metadata_invalid, usize::from(discarded));
                    assert_eq!(bundles["fake_alias"].bids.len(), 1, "{stage}");
                    assert!(bundles["fake_alias"].dispatched);
                    assert!(completed.outcome().selected_bid(0).is_some());
                    completed.finish(CompletionStatus::Success);
                    drop(completed);
                    assert_eq!(ledger.in_use(), 0);
                    assert_eq!(gate.in_use(), 0);
                }
            }
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(super) enum OutcomeRow {
            Ready,
            ExplicitReject,
            ProcessedDropsAll,
            ReceiverDropsAll,
            RawDropsAll,
            AggregateDropsAll,
            MissingHost,
            LiveNoBids,
            ProcessedCapacity,
            ReceiverCapacity,
            RawCapacity,
            RawCapacityNoSibling,
            AggregateCapacity,
            FinalCapacity,
        }

        impl OutcomeRow {
            fn capacity_failure(self) -> Option<(GeneralStage, Option<usize>)> {
                match self {
                    Self::ProcessedCapacity => Some((GeneralStage::ProcessedAuctionRequest, None)),
                    Self::ReceiverCapacity => Some((GeneralStage::BidderRequest, Some(0))),
                    Self::RawCapacity => Some((GeneralStage::RawBidderResponse, Some(0))),
                    Self::RawCapacityNoSibling => Some((GeneralStage::RawBidderResponse, Some(1))),
                    Self::AggregateCapacity => Some((GeneralStage::AllProcessedBidResponses, None)),
                    Self::FinalCapacity => Some((GeneralStage::AuctionResponse, None)),
                    _ => None,
                }
            }

            fn two_calls(self) -> bool {
                matches!(
                    self,
                    Self::RawCapacity | Self::AggregateCapacity | Self::FinalCapacity
                )
            }
        }

        fn outcome_corpus(row: OutcomeRow) -> GeneralCorpus {
            if matches!(
                row,
                OutcomeRow::ReceiverDropsAll | OutcomeRow::ReceiverCapacity
            ) {
                // These rows need the already funded receiver-stage corpus, not
                // a processed-only record whose receiver-stage population is zero.
                GeneralCorpus::new(Case::MaskOnlyReceiver).unwrap()
            } else {
                GeneralCorpus::with_recipients(Case::Processed {
                    writer_first: false,
                    raw: if row == OutcomeRow::RawDropsAll {
                        Action::Exclude
                    } else {
                        Action::Continue
                    },
                    aggregate: if row == OutcomeRow::AggregateDropsAll {
                        Action::Exclude
                    } else {
                        Action::Continue
                    },
                    final_selected: 1,
                })
                .unwrap()
            }
        }

        pub(super) fn outcome_inputs(row: OutcomeRow) -> (BidRequest, super::ModulePolicy) {
            let corpus = outcome_corpus(row);
            corpus.admit().unwrap();
            let (mut request, mut policy) = corpus.into_parts();
            request.tmax = Some(100);
            if row != OutcomeRow::LiveNoBids {
                request.ext = Some(
                    serde_json::from_value(json!({
                        "prebid": {"returnallbidstatus": true}
                    }))
                    .unwrap(),
                );
            }
            policy.enrichment.clear();
            policy.analytics.clear();
            policy.general.raw_bidder_response.clear();
            policy.general.all_processed_bid_responses.clear();
            policy.general.auction_response.clear();
            let settings = policy.general_settings.as_mut().unwrap();
            let reader = &mut settings.fake_general_reader.as_mut().unwrap().settings;
            let writer = &mut settings.fake_general_writer.as_mut().unwrap().settings;
            match row {
                OutcomeRow::ExplicitReject => {
                    policy.general.processed_auction_request = vec!["fake_general_reader".into()];
                    reader.processed_action = Some("reject".into());
                    reader.processed_when = Some("always".into());
                    reader.processed_index = None;
                }
                OutcomeRow::ProcessedDropsAll => {
                    reader.processed_when = Some("always".into());
                    writer.processed_action = Some("exclude".into());
                    writer.processed_index = Some(1);
                }
                OutcomeRow::ReceiverDropsAll | OutcomeRow::ReceiverCapacity => {
                    policy.general.processed_auction_request.clear();
                    policy.general.bidder_request = vec!["fake_general_writer".into()];
                    if row == OutcomeRow::ReceiverDropsAll {
                        writer.receiver_action = Some("reject".into());
                        writer.receiver_when = Some("always".into());
                    }
                }
                OutcomeRow::RawDropsAll => {
                    policy.general.raw_bidder_response = vec!["fake_general_writer".into()];
                    writer.raw_action = Some("exclude".into());
                    writer.raw_index = Some(0);
                }
                OutcomeRow::AggregateDropsAll => {
                    policy.general.all_processed_bid_responses = vec!["fake_general_writer".into()];
                    writer.aggregate_action = Some("exclude".into());
                    writer.aggregate_index = Some(0);
                }
                OutcomeRow::RawCapacity | OutcomeRow::RawCapacityNoSibling => {
                    if row == OutcomeRow::RawCapacity {
                        policy.general.processed_auction_request.clear();
                    }
                    policy.general.raw_bidder_response = vec!["fake_general_writer".into()];
                }
                OutcomeRow::AggregateCapacity => {
                    policy.general.processed_auction_request.clear();
                    policy.general.all_processed_bid_responses = vec!["fake_general_writer".into()];
                }
                OutcomeRow::FinalCapacity => {
                    policy.general.processed_auction_request.clear();
                    policy.general.auction_response = vec!["fake_general_writer".into()];
                }
                OutcomeRow::Ready
                | OutcomeRow::MissingHost
                | OutcomeRow::LiveNoBids
                | OutcomeRow::ProcessedCapacity => {}
            }
            (request, policy)
        }

        fn live_outcomes(binding: &NativeBinding<'_>) {
            use edgezero_core::response_egress::ResponseEgressDeadline;

            for row in [
                OutcomeRow::Ready,
                OutcomeRow::ExplicitReject,
                OutcomeRow::ProcessedDropsAll,
                OutcomeRow::ReceiverDropsAll,
                OutcomeRow::RawDropsAll,
                OutcomeRow::AggregateDropsAll,
                OutcomeRow::MissingHost,
                OutcomeRow::LiveNoBids,
                OutcomeRow::ProcessedCapacity,
                OutcomeRow::ReceiverCapacity,
                OutcomeRow::RawCapacity,
                OutcomeRow::RawCapacityNoSibling,
                OutcomeRow::AggregateCapacity,
                OutcomeRow::FinalCapacity,
            ] {
                let seed = Case::Processed {
                    writer_first: false,
                    raw: Action::Continue,
                    aggregate: Action::Continue,
                    final_selected: 1,
                };
                let corpus = outcome_corpus(row);
                let profile = install(&corpus, NativeEvidence::Reviewed(binding)).unwrap();
                let mut host = Fixture::new(
                    profile,
                    if row.two_calls() {
                        Case::Receiver
                    } else {
                        seed
                    },
                );
                let (request, policy) = outcome_inputs(row);
                if row == OutcomeRow::MissingHost {
                    host.boundary_read = BoundaryRead::MissingGeneral;
                }
                if row == OutcomeRow::ReceiverDropsAll
                    || row == OutcomeRow::ReceiverCapacity
                    || row.two_calls()
                {
                    host.script.boundary_case(None, None);
                }
                if row == OutcomeRow::LiveNoBids {
                    host.script.replace_bidder_responses(vec![BidderCallResult {
                        transport_reach: auctioneer_exchange::TransportReach::Reached,
                        result: Ok(BidderHttpResponse::new(
                            200,
                            Vec::new(),
                            serde_json::to_vec(
                                &json!({"id": "fake_module_auction", "seatbid": []}),
                            )
                            .unwrap(),
                        )),
                        elapsed: Duration::ZERO,
                    }]);
                }
                let config = direct_config(policy);
                let demand = ModuleDemand::measure(config.modules.as_deref().unwrap()).unwrap();
                host.profile
                    .module_resources()
                    .unwrap()
                    .admit_demand(&demand)
                    .unwrap_or_else(|error| {
                        panic!("{row:?} exceeds its existing fixture domain: {error:?}")
                    });
                let original_request = to_value(&request).unwrap();
                let original_config = to_value(&config).unwrap();
                let total = host.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                let logs = super::finite_tcf::LogScope::new();
                let before_factories =
                    auctioneer_provider::test_support::fake_general::settings_constructions();
                let prepared = prepare_auction(
                    &config,
                    AuctionInput::Typed {
                        request: &request,
                        headers: RequestHeaders::default(),
                    },
                    host.services(),
                    funding,
                )
                .unwrap();
                let completed = if let Some((stage, receiver)) = row.capacity_failure() {
                    block_on(with_failure(stage, receiver, prepared.run()))
                } else {
                    block_on(prepared.run())
                }
                .unwrap();
                let rejection = matches!(
                    row,
                    OutcomeRow::ExplicitReject
                        | OutcomeRow::MissingHost
                        | OutcomeRow::ProcessedCapacity
                );
                let no_live = matches!(
                    row,
                    OutcomeRow::ProcessedDropsAll | OutcomeRow::ReceiverDropsAll
                );
                let sent = !rejection && !no_live;
                let calls = if row.two_calls() { 2 } else { u32::from(sent) };
                let bids = matches!(
                    row,
                    OutcomeRow::Ready
                        | OutcomeRow::ReceiverCapacity
                        | OutcomeRow::RawCapacity
                        | OutcomeRow::FinalCapacity
                );
                assert_eq!(
                    completed.outcome().is_general_rejected(),
                    rejection,
                    "{row:?}"
                );
                assert_eq!(
                    completed.outcome().selected_bid(0).is_some(),
                    bids,
                    "{row:?}"
                );
                assert_eq!(
                    host.script.counts(),
                    native_script::Counts {
                        enrichment: 0,
                        analytics: 0,
                        bidder_calls: calls,
                    },
                    "{row:?}"
                );
                assert_eq!(
                    logs.counts().missing,
                    usize::from(row == OutcomeRow::MissingHost)
                );
                assert_eq!(
                    logs.counts().general_engine,
                    [
                        usize::from(row == OutcomeRow::ProcessedCapacity),
                        usize::from(row == OutcomeRow::ReceiverCapacity),
                        usize::from(matches!(
                            row,
                            OutcomeRow::RawCapacity | OutcomeRow::RawCapacityNoSibling
                        )),
                        usize::from(row == OutcomeRow::AggregateCapacity),
                        usize::from(row == OutcomeRow::FinalCapacity),
                    ],
                    "{row:?}"
                );
                assert_eq!(
                    auctioneer_provider::test_support::fake_general::settings_constructions()
                        > before_factories,
                    !matches!(
                        row,
                        OutcomeRow::MissingHost
                            | OutcomeRow::ProcessedCapacity
                            | OutcomeRow::AggregateCapacity
                            | OutcomeRow::FinalCapacity
                    )
                );
                if matches!(
                    row,
                    OutcomeRow::ProcessedCapacity
                        | OutcomeRow::AggregateCapacity
                        | OutcomeRow::FinalCapacity
                ) {
                    assert_eq!(
                        auctioneer_provider::test_support::fake_general::settings_constructions(),
                        before_factories
                    );
                }
                if let Some(selected) = completed.outcome().selected_bid(0) {
                    assert_eq!(
                        selected.requested_bidder.as_str(),
                        if row == OutcomeRow::FinalCapacity {
                            "fake_aaa"
                        } else {
                            "fake_alias"
                        }
                    );
                    assert_eq!(selected.bid.bid.id, "fake_bid");
                    assert_eq!(selected.bid.bid.impid, "fake_imp");
                    assert_eq!(to_value(selected.bid.bid.price).unwrap(), json!(1.5_f64));
                }
                for name in ["fake_aaa", "fake_alias"] {
                    let Some(bundle) = completed.outcome().bidders().get(name) else {
                        assert!(
                            rejection,
                            "{row:?}: a participating receiver must retain its outcome"
                        );
                        continue;
                    };
                    assert_eq!(
                        bundle.dispatched,
                        row.two_calls() || (sent && name == "fake_alias"),
                        "{row:?} {name}"
                    );
                    let dropped = no_live || (sent && name == "fake_aaa");
                    let expected: &[(u32, &str)] = match (row, name) {
                        (OutcomeRow::ReceiverCapacity, "fake_aaa") => {
                            &[(10999, "General receiver stage unavailable")]
                        }
                        (OutcomeRow::RawCapacity, "fake_aaa")
                        | (OutcomeRow::RawCapacityNoSibling, "fake_alias") => {
                            &[(10999, "general receiver processing unavailable")]
                        }
                        (OutcomeRow::AggregateCapacity | OutcomeRow::FinalCapacity, _) => &[],
                        _ if dropped => &[(10999, "general policy rejected receiver")],
                        _ => &[],
                    };
                    let warnings = bundle
                        .warnings
                        .iter()
                        .map(|warning| (warning.code, warning.message.as_str()))
                        .collect::<Vec<_>>();
                    assert_eq!(warnings, expected, "{row:?} {name}");
                    assert!(bundle.errors.is_empty(), "{row:?} {name}");
                    assert_eq!(
                        bundle.bids.len(),
                        usize::from(
                            row == OutcomeRow::FinalCapacity || (bids && name == "fake_alias")
                        ),
                        "{row:?} {name}"
                    );
                }
                let prebid_failure = match row {
                    OutcomeRow::AggregateCapacity => {
                        Some("general aggregate processing unavailable")
                    }
                    OutcomeRow::FinalCapacity => Some("general final observation unavailable"),
                    _ => None,
                };
                if let Some(message) = prebid_failure {
                    let warnings = completed
                        .outcome()
                        .response_material()
                        .prebid_warnings
                        .iter()
                        .map(|warning| (warning.code, warning.message.as_str()))
                        .collect::<Vec<_>>();
                    assert_eq!(warnings, [(10999, message)], "{row:?}");
                } else {
                    assert!(
                        completed
                            .outcome()
                            .response_material()
                            .prebid_warnings
                            .is_empty()
                    );
                }
                assert!(
                    completed
                        .outcome()
                        .response_material()
                        .seatnonbid
                        .is_empty()
                );
                let mut response = completed.into_wire_response().unwrap();
                let wire = to_value(response.response()).unwrap();
                assert_eq!(wire["id"], "fake_module_auction");
                let expected_nbr = if rejection {
                    Some(json!(0))
                } else if no_live {
                    // Spec's #286 invalid-request correction, not legacy 7.
                    Some(json!(2))
                } else {
                    None
                };
                assert_eq!(wire.get("nbr"), expected_nbr.as_ref());
                if rejection {
                    assert_eq!(wire["seatbid"], json!([]));
                } else if !bids {
                    assert!(wire.get("seatbid").is_none());
                }
                assert_eq!(
                    wire.get("cur").and_then(serde_json::Value::as_str),
                    bids.then_some("USD")
                );
                let mut expected_ext =
                    json!({"tmaxrequest": 100, "prebid": {"auctiontimestamp": 0}});
                if row.two_calls() {
                    expected_ext["responsetimemillis"] = json!({"fake_aaa": 0, "fake_alias": 0});
                } else if sent {
                    expected_ext["responsetimemillis"] = json!({"fake_alias": 0});
                }
                if let Some(message) = prebid_failure {
                    expected_ext["warnings"] =
                        json!({"prebid": [{"code": 10999, "message": message}]});
                } else if row == OutcomeRow::RawCapacity {
                    expected_ext["warnings"] = json!({"fake_aaa": [{"code": 10999,
                        "message": "general receiver processing unavailable"}]});
                } else if row == OutcomeRow::ReceiverCapacity {
                    expected_ext["warnings"] = json!({"fake_aaa": [{"code": 10999,
                        "message": "General receiver stage unavailable"}]});
                } else if no_live {
                    expected_ext["warnings"] = json!({
                        "fake_aaa": [{"code": 10999, "message": "general policy rejected receiver"}],
                        "fake_alias": [{"code": 10999, "message": "general policy rejected receiver"}]
                    });
                } else if sent {
                    expected_ext["warnings"] = json!({"fake_aaa": [
                        {"code": 10999, "message": "general policy rejected receiver"}
                    ]});
                    if row == OutcomeRow::RawCapacityNoSibling {
                        expected_ext["warnings"]["fake_alias"] = json!([{"code": 10999,
                            "message": "general receiver processing unavailable"}]);
                    }
                }
                assert_eq!(wire["ext"], expected_ext, "{row:?}");
                let http = auctioneer_core::test_support::auction_response::render(
                    &mut response,
                    host.clock.as_ref(),
                )
                .unwrap();
                assert_eq!(http.status().as_u16(), 200, "{row:?}");
                assert_eq!(http.headers()["content-type"], "application/json");
                assert!(http.extensions().get::<ResponseEgressDeadline>().is_some());
                let body = http.into_body().into_bytes().unwrap();
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&body).unwrap(),
                    wire,
                    "{row:?}"
                );
                assert_eq!(to_value(&request).unwrap(), original_request);
                assert_eq!(to_value(&config).unwrap(), original_config);
                assert_eq!(ledger.in_use(), total);
                assert_eq!(gate.in_use(), 1);
                response.finish(CompletionStatus::Success);
                response.finish(CompletionStatus::Success);
                assert_eq!(host.script.counts().analytics, 0);
                drop(response);
                assert_eq!(ledger.in_use(), 0);
                assert_eq!(gate.in_use(), 0);
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
            }
        }

        fn observe<T>(work: impl FnOnce() -> T) -> (T, Duration, u64, u64) {
            let baseline = alloc_track::reset_peak();
            let started = std::time::Instant::now();
            let value = std::hint::black_box(work());
            let elapsed = started.elapsed();
            let peak = alloc_track::peak_since(baseline);
            let retained =
                u64::try_from(alloc_track::live().saturating_sub(baseline).max(0)).unwrap();
            (value, elapsed, peak, retained)
        }

        fn check_measurement_subset(
            profile: &AuctionResourceProfile,
            policy: &super::ModulePolicy,
        ) {
            use auctioneer_core::config::module_settings::RuntimeModuleSettings;
            use auctioneer_exchange::context::ModuleExecutionInput;
            use auctioneer_provider::module_resources::{ModuleDemand, ModuleExecutionSelection};
            let qualified = profile.module_resources().unwrap();
            assert_eq!(qualified.catalog_costs(), profile.inputs().catalog_costs);
            assert!(
                policy
                    .general
                    .entries()
                    .iter()
                    .all(|(_, names)| names.is_empty())
            );
            let demand = ModuleDemand::measure(policy).unwrap();
            qualified.admit_demand(&demand).unwrap();
            assert_eq!(demand.measured().active_owners, 1);
            let retained = RuntimeModuleSettings::project(policy);
            let enrichment = auctioneer_provider::enrichment::registrations()
                .iter()
                .filter(|owner| policy.enrichment.iter().any(|key| key == owner.key))
                .collect::<Vec<_>>();
            let analytics = auctioneer_provider::analytics::registrations()
                .iter()
                .filter(|owner| policy.analytics.iter().any(|key| key == owner.key))
                .collect::<Vec<_>>();
            assert_eq!(enrichment.len().checked_add(analytics.len()).unwrap(), 1);
            let selected =
                ModuleExecutionSelection::new(retained.as_view(), None, &enrichment, &analytics);
            qualified.admit_execution(&selected).unwrap();
            let context = ModuleExecutionInput::try_new(
                qualified,
                selected,
                policy.request_timing,
                policy.analytics_timing,
            )
            .unwrap();
            assert!(std::ptr::eq(context.resources(), qualified));
            assert_eq!(
                context.resources().catalog_costs(),
                profile.inputs().catalog_costs
            );
        }

        fn hot_path_measurements(binding: &NativeBinding<'_>) {
            use crate::module_hot_path_measurement::{
                Case as MeasurementCase, Dispatch, Phase, SAMPLES, Series, WARMUPS,
            };
            use auctioneer_core::auction::SchemaAllowance;
            use auctioneer_runtime::CatalogResourceCosts;
            for case in [
                MeasurementCase::Absent,
                MeasurementCase::Disabled,
                MeasurementCase::EnrichmentAuthorized,
                MeasurementCase::EnrichmentDenied,
                MeasurementCase::AnalyticsReady,
                MeasurementCase::AnalyticsPending,
            ] {
                let mut response_series = Series::new();
                let mut handoff_series = Series::new();
                let mut delivery_series = Series::new();
                let analytics = matches!(
                    case,
                    MeasurementCase::AnalyticsReady | MeasurementCase::AnalyticsPending
                );
                for iteration in 0..WARMUPS + SAMPLES {
                    let corpus = GeneralCorpus::with_recipients(Case::Processed {
                        writer_first: false,
                        raw: Action::Continue,
                        aggregate: Action::Continue,
                        final_selected: 1,
                    })
                    .unwrap();
                    corpus.admit().unwrap();
                    let ordinary =
                        matches!(case, MeasurementCase::Absent | MeasurementCase::Disabled);
                    let profile = if ordinary {
                        AuctionResourceProfile::new(
                            crate::config_funding_support::resource_inputs(
                                CatalogResourceCosts::UNCHANGED,
                            ),
                            SchemaAllowance::Disabled,
                        )
                        .unwrap()
                    } else {
                        install(&corpus, NativeEvidence::Reviewed(binding)).unwrap()
                    };
                    assert_eq!(profile.module_resources().is_none(), ordinary);
                    let mut host =
                        Fixture::new_with_executor_mode(profile, Case::Receiver, analytics);
                    let (mut request, mut policy) = corpus.into_parts();
                    request.tmax = Some(100);
                    policy.general = Default::default();
                    policy.general_settings = None;
                    if !matches!(
                        case,
                        MeasurementCase::EnrichmentAuthorized | MeasurementCase::EnrichmentDenied
                    ) {
                        policy.enrichment.clear();
                    }
                    if !analytics {
                        policy.analytics.clear();
                    }
                    if case == MeasurementCase::EnrichmentDenied {
                        host.boundary_read = BoundaryRead::DeniedEnrichment;
                    }
                    if analytics {
                        host.script
                            .hold_analytics(case == MeasurementCase::AnalyticsPending);
                    }
                    host.script.boundary_case(
                        None,
                        Some(if case == MeasurementCase::EnrichmentAuthorized {
                            b"\"tmax\":71".as_slice()
                        } else {
                            b"\"tmax\":100".as_slice()
                        }),
                    );
                    let mut config = direct_config(policy);
                    if case == MeasurementCase::Absent {
                        config.modules = None;
                    }
                    if case == MeasurementCase::Disabled {
                        config.modules = Some(Box::default());
                    }
                    if !ordinary {
                        // Coverage is a subset check, not replacement of the
                        // exact catalog/envelope record or its complete funding.
                        check_measurement_subset(&host.profile, config.modules.as_deref().unwrap());
                    }
                    let total = host.profile.derived().auction_charges.total().unwrap();
                    let ledger = Arc::new(AuctionBudget::new(total));
                    let gate =
                        AdmissionGate::new(host.profile.inputs().limits.max_concurrent_auctions);
                    let funding =
                        AuctionFunding::prepay(&host.profile, &ledger, gate.try_acquire().unwrap())
                            .unwrap();
                    let mut services = host.services();
                    if !analytics {
                        services.analytics_host = None;
                    }
                    let ((mut response, encoded), elapsed, peak, retained) = observe(|| {
                        let prepared = prepare_auction(
                            std::hint::black_box(&config),
                            AuctionInput::Typed {
                                request: std::hint::black_box(&request),
                                headers: RequestHeaders::default(),
                            },
                            services,
                            funding,
                        )
                        .unwrap();
                        let completed = block_on(prepared.run()).unwrap();
                        let response = completed.into_wire_response().unwrap();
                        let encoded = serde_json::to_vec(response.response()).unwrap();
                        (response, encoded)
                    });
                    let counts = host.script.counts();
                    assert_eq!(
                        counts,
                        native_script::Counts {
                            enrichment: u32::from(case == MeasurementCase::EnrichmentAuthorized),
                            analytics: 0,
                            bidder_calls: 2,
                        }
                    );
                    assert_eq!(host.executor.state(), (false, false));
                    assert!(!response.response().seatbid.is_empty());
                    assert!(peak <= total);
                    assert_eq!(ledger.in_use(), total);
                    if let Some(index) = iteration.checked_sub(WARMUPS) {
                        response_series.record(
                            index,
                            elapsed,
                            peak,
                            retained,
                            Dispatch {
                                bidder_calls: u64::from(counts.bidder_calls),
                                enrichment_calls: u64::from(counts.enrichment),
                                ..Dispatch::default()
                            },
                        );
                    }
                    let ((), elapsed, peak, retained) =
                        observe(|| response.finish(CompletionStatus::Success));
                    assert_eq!(host.script.counts(), counts);
                    assert_eq!(host.executor.state(), (analytics, false));
                    response.finish(CompletionStatus::Success);
                    assert_eq!(serde_json::to_vec(response.response()).unwrap(), encoded);
                    if analytics {
                        assert_eq!(host.aux_work.in_use(), host.peak());
                        assert_eq!(host.aux_gate.in_use(), 1);
                        if let Some(index) = iteration.checked_sub(WARMUPS) {
                            handoff_series.record(
                                index,
                                elapsed,
                                peak,
                                retained,
                                Dispatch {
                                    handoffs: u64::from(host.executor.state().0),
                                    ..Dispatch::default()
                                },
                            );
                        }
                    }
                    drop(response);
                    drop(encoded);
                    assert_eq!(ledger.in_use(), 0);
                    assert_eq!(gate.in_use(), 0);
                    if analytics {
                        // No auction/result owner remains when the owned start is
                        // invoked on this lane. Pending delivery cannot delay it.
                        let ((), elapsed, peak, retained) = observe(|| {
                            host.executor.run_deferred(
                                &host.script,
                                case == MeasurementCase::AnalyticsPending,
                            )
                        });
                        assert_eq!(host.executor.state(), (true, true));
                        assert_eq!(host.script.counts().analytics, 1);
                        assert!(peak <= host.peak());
                        if let Some(index) = iteration.checked_sub(WARMUPS) {
                            delivery_series.record(
                                index,
                                elapsed,
                                peak,
                                retained,
                                Dispatch {
                                    analytics_calls: u64::from(host.script.counts().analytics),
                                    ..Dispatch::default()
                                },
                            );
                        }
                    }
                    assert_eq!(host.aux_work.in_use(), 0);
                    assert_eq!(host.aux_gate.in_use(), 0);
                }
                response_series.report(case, Phase::Response);
                if analytics {
                    handoff_series.report(case, Phase::Handoff);
                    delivery_series.report(case, Phase::Delivery);
                }
            }
        }

        pub(super) fn completion(binding: &NativeBinding<'_>) {
            for case in [
                Case::Processed {
                    writer_first: false,
                    raw: Action::Continue,
                    aggregate: Action::Continue,
                    final_selected: 1,
                },
                Case::Processed {
                    writer_first: true,
                    raw: Action::Continue,
                    aggregate: Action::Continue,
                    final_selected: 1,
                },
                Case::Receiver,
            ] {
                let (host, corpus) = fixture(binding, case);
                let mut response = host.run(corpus);
                let calls = if matches!(case, Case::Receiver) { 2 } else { 1 };
                assert_eq!(host.aux_work.in_use(), host.peak());
                assert_eq!(host.aux_gate.in_use(), 1);
                let baseline = alloc_track::reset_peak();
                let logs = super::finite_tcf::LogScope::new();
                let before_logs = logs.counts();
                native_script::finish_success(
                    &mut response,
                    &host.script,
                    &host.executor,
                    calls,
                    host.clock.now_monotonic(),
                );
                let after_logs = logs.counts();
                assert_eq!(
                    after_logs.started,
                    before_logs.started.checked_add(1).unwrap()
                );
                assert_eq!(
                    after_logs.acknowledged,
                    before_logs.acknowledged.checked_add(1).unwrap()
                );
                assert_eq!(after_logs.uncompleted, before_logs.uncompleted);
                assert!(alloc_track::peak_since(baseline) <= host.peak());
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
                assert_eq!(response.response().id, "fake_module_auction");
            }
            admission_limits(binding);
            host_capability_admission(binding);
            construction_pair(binding);
            timing_and_role_boundaries();
            unsent_responses_do_not_invoke_raw_hooks(binding);
            rejected_receivers_do_not_consume_a_nonexistent_dispatch_window(binding);
            mixed_policy_rejection_is_not_a_sibling_construction_timeout(binding);
            transport_reach_controls_retained_general_state(binding);
            denied_general_preserves_late_bidder_dispatch(binding);
            response_engine_failure_discards_browser_auctions(binding);
            inapplicable_enrichment_makes_no_call(binding);
            response_metadata_siblings(binding);
            live_outcomes(binding);
            analytics_after_early_outcomes_retains_general_read_isolation(binding);
            hot_path_measurements(binding);
        }

        pub(super) fn refusals(binding: &NativeBinding<'_>) {
            for status in [CompletionStatus::Error, CompletionStatus::Cancelled] {
                let (host, corpus) = fixture(binding, Case::Receiver);
                let mut response = host.run(corpus);
                assert_eq!(host.aux_work.in_use(), host.peak());
                let logs = super::finite_tcf::LogScope::new();
                let before_logs = logs.counts();
                native_script::finish_without_delivery(
                    &mut response,
                    status,
                    &host.script,
                    &host.executor,
                    2,
                    host.clock.now_monotonic(),
                );
                let after_logs = logs.counts();
                assert_eq!(after_logs.started, before_logs.started);
                assert_eq!(after_logs.acknowledged, before_logs.acknowledged);
                assert_eq!(
                    after_logs.uncompleted,
                    before_logs.uncompleted.checked_add(1).unwrap()
                );
                assert_eq!(host.aux_work.in_use(), 0);
                assert_eq!(host.aux_gate.in_use(), 0);
                assert_eq!(response.response().id, "fake_module_auction");
            }
            let (host, corpus) = fixture(binding, Case::Receiver);
            let occupied = host.aux_work.reserve_owned(host.aux_work.limit()).unwrap();
            let mut response = host.run(corpus);
            native_script::assert_before_completion(&host.script, &host.executor, 2);
            response.finish(CompletionStatus::Success);
            native_script::assert_before_completion(&host.script, &host.executor, 2);
            assert_eq!(host.aux_work.in_use(), host.aux_work.limit());
            assert_eq!(host.aux_gate.in_use(), 0);
            drop(occupied);
            assert_eq!(host.aux_work.in_use(), 0);
        }
    }

    #[test]
    fn finite_general_live_processed_orders_outlive_authoring_policy() {
        finite_live::native_case(finite_live::processed_orders);
    }

    #[test]
    fn finite_general_live_receiver_writes_remain_scoped() {
        finite_live::native_case(|binding| {
            finite_live::receiver_writes(binding);
            finite_live::direct_host_boundary(binding);
        });
    }

    #[test]
    fn finite_recipients_live_enrichment_and_analytics_complete_once() {
        finite_live::native_case(finite_recipients::completion);
    }

    #[test]
    fn finite_recipients_live_cancellation_and_aux_refusal_do_not_dispatch_analytics() {
        finite_live::native_case(finite_recipients::refusals);
    }

    mod finite_tcf {
        use super::finite_fixture::{TcfOwnership, direct_request};
        use super::finite_live::NativeBinding;
        use super::{ANALYTICS_ENDPOINT, ENRICHMENT_ENDPOINT, ModulePolicy, recipient_document};
        use auctioneer_config::modules::Role;
        use auctioneer_config_data::types::BidderImplementationBinding;
        use auctioneer_core::auction::{
            AnalyticsHost, AuctionFunding, AuctionInput, AuctionResourceInputs,
            AuctionResourceProfile, AuctionServices, CompletedResponse, CompletionStatus,
            PostEgressExecutor, SchemaAllowance, prepare_auction,
        };
        use auctioneer_core::config::AuctioneerAppConfig;
        use auctioneer_exchange::module_transport::ModuleTransport;
        use auctioneer_exchange::{
            AuctionDeadline, BidderCall, BidderCallResult, BidderFanout, FanoutInternalError,
        };
        use auctioneer_openrtb::RequestHeaders;
        use auctioneer_openrtb::types::bid_request::BidRequest;
        use auctioneer_privacy::gcl::{CmpRecord, Gcl};
        use auctioneer_privacy::gvl::{Gvl, GvlStore};
        use auctioneer_privacy::tcf::parse_tcf_v2;
        use auctioneer_privacy::test_support::tc_encode::{
            RangeEntrySpec, VendorSectionSpec, encode_core, valid_core_spec, with_minimal_dv,
        };
        use auctioneer_privacy::{Component, HostRestrictionSource, HostRestrictions};
        use auctioneer_provider::catalog::QualifiedCatalogContribution;
        use auctioneer_provider::module_resources::{
            ModuleDemand, ModuleResourceEnvelope, ModuleResourceRecord, ModuleResourceRequirements,
            QualifiedModuleResources,
        };
        use auctioneer_provider::{
            BidderHttpResponse, BidderRegistry, EntryPoint, ValidatedRegistryPlan, module_settings,
        };
        use auctioneer_runtime::aux_work::AuxWorkBudget;
        use auctioneer_runtime::{
            AdmissionGate, AuctionBudget, AuxGate, CatalogResourceCosts, Clock, FakeClock,
            SeededRng,
        };
        use futures::executor::block_on;
        use futures::future::LocalBoxFuture;
        use serde_json::{Map, Value, json, to_value};
        use std::cell::Cell;
        use std::collections::BTreeMap;
        use std::future::ready;
        use std::num::NonZeroU64;
        use std::sync::{Arc, Mutex, Once, OnceLock};
        use std::time::Duration;
        use time::macros::datetime;

        const WIRE: &str = "fake_wire_base";
        const READER: &str = "fake_general_reader";
        const WRITER: &str = "fake_general_writer";
        const CONSENT: &str = include_str!("valid_full_consent.txt");

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        enum Probe {
            Exact,
            Coarse,
            RequiredAlways,
            RequiredExact,
        }

        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        enum Row {
            Reader {
                probe: Probe,
                geo: bool,
                forbidden: bool,
            },
            Fetch {
                role: Role,
                allowed: bool,
                forbidden: bool,
            },
            Ids {
                allowed: bool,
                forbidden: bool,
            },
            Sf1 {
                allowed: bool,
                forbidden: bool,
            },
            ReaderSkip {
                fetch: bool,
                forbidden: bool,
            },
            Missing {
                reversed: bool,
                available: bool,
            },
            OptionalEnrichment {
                forbidden: bool,
            },
            OptionalAnalytics {
                forbidden: bool,
            },
        }

        impl Row {
            fn sf1(self) -> bool {
                !matches!(
                    self,
                    Self::Sf1 { allowed: false, .. }
                        | Self::OptionalEnrichment { .. }
                        | Self::OptionalAnalytics { .. }
                )
            }

            fn recipients(self) -> (bool, bool) {
                match self {
                    Self::Fetch {
                        role: Role::Enrichment,
                        ..
                    }
                    | Self::OptionalEnrichment { .. } => (true, false),
                    Self::Fetch {
                        role: Role::Analytics,
                        ..
                    }
                    | Self::OptionalAnalytics { .. } => (false, true),
                    Self::Ids { .. } | Self::Sf1 { .. } | Self::ReaderSkip { .. } => (true, true),
                    Self::Reader { .. }
                    | Self::Fetch {
                        role: Role::General,
                        ..
                    }
                    | Self::Missing { .. } => (false, false),
                }
            }

            fn reader(self) -> Option<(&'static str, &'static str, &'static str, bool)> {
                match self {
                    Self::Reader {
                        probe, forbidden, ..
                    } => Some(match probe {
                        Probe::Exact => (
                            "processed_auction_request",
                            "reject",
                            "present_exact_ipv4",
                            forbidden,
                        ),
                        Probe::Coarse => (
                            "processed_auction_request",
                            "reject",
                            "present_coarse_ipv4",
                            forbidden,
                        ),
                        Probe::RequiredAlways => ("bidder_request", "reject", "always", forbidden),
                        Probe::RequiredExact => {
                            ("bidder_request", "reject", "present_exact_ipv4", forbidden)
                        }
                    }),
                    Self::Fetch {
                        role: Role::General,
                        forbidden,
                        ..
                    } => Some(("processed_auction_request", "reject", "always", forbidden)),
                    Self::Ids { .. }
                    | Self::Sf1 { .. }
                    | Self::ReaderSkip { .. }
                    | Self::Missing { .. } => {
                        Some(("processed_auction_request", "continue", "", false))
                    }
                    Self::Fetch {
                        role: Role::Enrichment | Role::Analytics,
                        ..
                    }
                    | Self::OptionalEnrichment { .. }
                    | Self::OptionalAnalytics { .. } => None,
                }
            }
        }

        fn consent(sf1: bool) -> String {
            let mut spec = valid_core_spec();
            spec.purposes_consent = (1_u8..=11).collect();
            spec.special_feature_optins = vec![1];
            spec.vendor_consent = VendorSectionSpec::Range {
                max_vendor_id: 6000,
                entries: vec![RangeEntrySpec::Span(1, 6000)],
            };
            assert_eq!(with_minimal_dv(&encode_core(&spec)), CONSENT.trim());
            if !sf1 {
                spec.special_feature_optins.clear();
            }
            with_minimal_dv(&encode_core(&spec))
        }

        fn request_literal(row: Row) -> Value {
            json!({
                "id": "fake_module_auction", "imp": [{"id": "fake_imp",
                    "banner": {"w": 300_u32, "h": 250_u32},
                    "ext": {"prebid": {"bidder": {(WIRE): {}}}}}],
                "site": {"domain": "publisher.example", "publisher": {"id": "fake_account"}},
                "user": {"id": "fake_user", "consent": consent(row.sf1())},
                "device": {"ip": "8.8.8.8"}, "regs": {"gdpr": 1_u8}
            })
        }

        fn request(row: Row) -> BidRequest {
            let mut input = direct_request();
            let ext = input.imp[0].ext.as_mut().unwrap();
            let prebid = ext.prebid.as_mut().unwrap();
            prebid.bidder = BTreeMap::from([(WIRE.to_owned(), json!({}))]);
            let address = input.device.as_mut().unwrap().ip.as_mut().unwrap();
            assert_eq!(address.as_str(), "198.51.100.42");
            // Normalization removes TEST-NET-2. Reuse its longer backing for
            // the existing public-IP positive, without growing fixture storage.
            address.clear();
            address.push_str("8.8.8.8");
            input.user.as_mut().unwrap().consent = Some(consent(row.sf1()));
            input.regs.as_mut().unwrap().gdpr = Some(1);
            input
        }

        fn modules(row: Row) -> ModulePolicy {
            let mut document = recipient_document(false, false);
            let (enrichment, analytics) = row.recipients();
            if !enrichment {
                document["enrichment"] = json!([]);
            }
            if !analytics {
                document["analytics"] = json!([]);
            }
            let forbidden = match row {
                Row::Fetch { forbidden, .. }
                | Row::Ids { forbidden, .. }
                | Row::Sf1 { forbidden, .. }
                | Row::ReaderSkip { forbidden, .. }
                | Row::OptionalEnrichment { forbidden }
                | Row::OptionalAnalytics { forbidden } => forbidden,
                Row::Reader { .. } | Row::Missing { .. } => false,
            };
            document["enrichment_settings"]["fake_enrichment_recipient"]["settings"]["forbid_construction"] = json!(
                forbidden
                    && matches!(
                        row,
                        Row::Fetch {
                            role: Role::Enrichment,
                            ..
                        } | Row::OptionalEnrichment { .. }
                    )
            );
            document["analytics_settings"]["fake_analytics_recipient"]["settings"]["forbid_construction"] =
                json!(forbidden && analytics);
            if let Some((stage, action, predicate, sentinel)) = row.reader() {
                document["general"] = json!({(stage): [READER]});
                let prefix = if stage == "bidder_request" {
                    "receiver"
                } else {
                    "processed"
                };
                let mut settings = json!({"forbid_factory": sentinel});
                settings[format!("{prefix}_action")] = json!(action);
                if !predicate.is_empty() {
                    settings[format!("{prefix}_when")] = json!(predicate);
                }
                document["general_settings"] = json!({(READER): {"settings": settings}});
            }
            if let Row::Missing { reversed, .. } = row {
                let order = if reversed {
                    [WRITER, READER]
                } else {
                    [READER, WRITER]
                };
                document["general"] = json!({"processed_auction_request": order});
                document["general_settings"] = json!({
                    (READER): {"settings": {"forbid_factory": true}},
                    (WRITER): {"settings": {"forbid_factory": true}}
                });
            }
            serde_json::from_value(document).unwrap()
        }

        fn config(row: Row) -> AuctioneerAppConfig {
            let mut settings: AuctioneerAppConfig = serde_json::from_value(json!({
                "schema_version": 1_u8,
                "host": {"gdpr": {"enabled": true, "tcf2": {"enabled": true,
                    "purposes": {"2": {"enforce_algo": "full", "enforce_purpose": "disabled",
                        "enforce_vendors": "disabled"}},
                    "special_features": {"1": {"enforce": "enabled", "vendor_exceptions": [WIRE]}}
                }}},
                "accounts": {"fake_account": {"gdpr": {"enabled": "unset"},
                    "privacy": {"ipv4": {"anon_keep_bits": 24_u8}}}},
                "bidders": {(WIRE): {"enabled": true, "implementation": "fake_integer_probe",
                    "settings": {"primary_number": 7_i64, "secondary_number": 11_i64}}}
            }))
            .unwrap();
            settings.modules = Some(Box::new(modules(row)));
            settings
        }

        fn authority_literal(version: u16) -> Value {
            let purposes: Map<String, Value> = (1_u8..=10)
                .map(|id| (id.to_string(), json!({"id": id, "name": "Purpose"})))
                .collect();
            json!({
                "gvlSpecificationVersion": 3_u32, "tcfPolicyVersion": 5_u32,
                "vendorListVersion": version, "lastUpdated": "2026-07-01T00:00:00Z",
                "purposes": purposes, "specialPurposes": {}, "features": {},
                "specialFeatures": {"1": {"id": 1_u8, "name": "Geolocation"}},
                "vendors": {"8": {"id": 8_u16, "name": "Vendor", "purposes": [1_u8,2_u8,3_u8,4_u8,5_u8,6_u8,7_u8,8_u8,9_u8,10_u8],
                    "legIntPurposes": [], "flexiblePurposes": [], "specialFeatures": [1_u8]}}
            })
        }

        fn authorities() -> (GvlStore, Gcl) {
            let parsed = parse_tcf_v2(CONSENT.trim()).unwrap();
            let gvl = Gvl::load_from_json(
                &authority_literal(parsed.vendor_list_version).to_string(),
                None,
            )
            .unwrap();
            (
                GvlStore::for_test(vec![(3, u32::from(parsed.vendor_list_version), gvl)]),
                Gcl::for_test(
                    vec![CmpRecord {
                        id: parsed.cmp_id,
                        deleted_date: None,
                    }],
                    datetime!(2027-01-01 00:00 UTC),
                ),
            )
        }

        impl HostRestrictionSource for Row {
            fn restrictions(&self, _: &str, _: &str) -> HostRestrictions {
                permitted()
            }

            fn module_restrictions(&self, component: Component<'_>) -> Option<HostRestrictions> {
                let mut ceilings = permitted();
                match component {
                    Component::General(READER) => match *self {
                        Self::Reader { geo, .. } => ceilings.allow_precise_geo = geo,
                        Self::Fetch {
                            role: Role::General,
                            allowed,
                            ..
                        } => ceilings.allow_fetch = allowed,
                        Self::Sf1 { .. } => ceilings.allow_precise_geo = false,
                        Self::ReaderSkip { fetch, .. } => ceilings.allow_fetch = fetch,
                        Self::Missing { .. } => ceilings.allow_fetch = false,
                        Self::Fetch {
                            role: Role::Enrichment | Role::Analytics,
                            ..
                        }
                        | Self::Ids { .. }
                        | Self::OptionalEnrichment { .. }
                        | Self::OptionalAnalytics { .. } => {}
                    },
                    Component::General(WRITER)
                        if matches!(
                            self,
                            Self::Missing {
                                available: false,
                                ..
                            }
                        ) =>
                    {
                        return None;
                    }
                    Component::General(WRITER)
                        if matches!(
                            self,
                            Self::Missing {
                                available: true,
                                ..
                            }
                        ) => {}
                    Component::Rtd("fake_enrichment_recipient") => {
                        if let Self::Fetch {
                            role: Role::Enrichment,
                            allowed,
                            ..
                        } = self
                        {
                            ceilings.allow_fetch = *allowed;
                        }
                        if matches!(self, Self::OptionalEnrichment { .. }) {
                            ceilings.allow_ids = false;
                            ceilings.allow_precise_geo = false;
                        }
                    }
                    Component::Analytics("fake_analytics_recipient") => match *self {
                        Self::Fetch {
                            role: Role::Analytics,
                            allowed,
                            ..
                        } => ceilings.allow_fetch = allowed,
                        Self::Ids { allowed, .. } => ceilings.allow_ids = allowed,
                        Self::ReaderSkip { .. } => ceilings.allow_ids = false,
                        Self::OptionalAnalytics { .. } => {
                            ceilings.allow_ids = false;
                            ceilings.allow_precise_geo = false;
                        }
                        Self::Reader { .. }
                        | Self::Fetch {
                            role: Role::General | Role::Enrichment,
                            ..
                        }
                        | Self::Sf1 { .. }
                        | Self::Missing { .. }
                        | Self::OptionalEnrichment { .. } => {}
                    },
                    Component::General(_)
                    | Component::Rtd(_)
                    | Component::Analytics(_)
                    | Component::Bidder(_) => return None,
                }
                Some(ceilings)
            }
        }

        fn permitted() -> HostRestrictions {
            HostRestrictions {
                allow_fetch: true,
                allow_ids: true,
                allow_precise_geo: true,
                allow_user_fpd: true,
                allow_tid: true,
            }
        }

        fn registry() -> &'static BidderRegistry {
            static REGISTRY: OnceLock<BidderRegistry> = OnceLock::new();
            REGISTRY.get_or_init(|| {
                let plan = ValidatedRegistryPlan::compiled().unwrap();
                let definition = plan.definition(WIRE).unwrap();
                assert_eq!(definition.implementation(), "fake_integer_probe");
                assert_eq!(definition.info().gvl_vendor_id.unwrap_or(0), 0);
                let mut built = BidderRegistry::new();
                built
                    .register_with_implementation(
                        definition.info(),
                        definition.implementation(),
                        definition.construct(),
                    )
                    .unwrap();
                built
            })
        }

        type Batch = Result<Vec<BidderCallResult>, FanoutInternalError>;

        struct Replies {
            enrichment: Option<BidderHttpResponse>,
            analytics: Option<BidderHttpResponse>,
            bidder: Option<BidderHttpResponse>,
            counts: [usize; 3],
        }

        struct Transport {
            clock: Arc<FakeClock>,
            replies: Mutex<Replies>,
        }

        pub(super) fn transport_layout() -> (usize, usize) {
            use std::mem::{align_of, size_of};
            (size_of::<Transport>(), align_of::<Transport>())
        }

        impl Transport {
            fn new(clock: Arc<FakeClock>, nodes: u32) -> Self {
                Self {
                    clock,
                    replies: Mutex::new(Replies {
                        enrichment: Some(http_response(&json!({"id": "1"}), nodes)),
                        analytics: Some(http_response(&json!({"id": "delivered"}), nodes)),
                        bidder: Some(http_response(
                            &json!({"id": "fake_module_auction", "cur": "USD",
                        "seatbid": [{"seat": "fake_upstream", "bid": [{"id": "fake_bid", "impid": "fake_imp",
                            "price": 1.5_f64, "adm": "fake_creative", "crid": "fake_creative_id",
                            "w": 300_u32, "h": 250_u32, "mtype": 1_u8}]}]}),
                            nodes,
                        )),
                        counts: [0; 3],
                    }),
                }
            }

            fn counts(&self) -> [usize; 3] {
                self.replies.lock().unwrap().counts
            }

            fn module(
                &self,
                role: Role,
                key: &'static str,
                calls: Vec<BidderCall>,
                cutoff: auctioneer_runtime::MonotonicInstant,
            ) -> Vec<BidderCallResult> {
                assert!(self.clock.now_monotonic() < cutoff);
                assert_eq!(calls.len(), 1);
                let call = calls.into_iter().next().unwrap();
                assert_eq!(call.request.method(), "POST");
                assert!(call.request.covered_imp_ids().next().is_none());
                let mut replies = self.replies.lock().unwrap();
                let reply = match role {
                    Role::Enrichment => {
                        assert_eq!(key, "fake_enrichment_recipient");
                        assert_eq!(call.request.url(), ENRICHMENT_ENDPOINT);
                        require_bytes(call.request.body(), br#""site_domain":"publisher.example""#);
                        assert!(!contains_bytes(call.request.body(), b"fake_user"));
                        assert!(!contains_bytes(call.request.body(), b"consent"));
                        assert_eq!(replies.counts[0], 0);
                        replies.counts[0] = 1;
                        replies.enrichment.take().unwrap()
                    }
                    Role::Analytics => {
                        assert_eq!(key, "fake_analytics_recipient");
                        assert_eq!(call.request.url(), ANALYTICS_ENDPOINT);
                        for expected in [
                            br#""outcome":"bids""#.as_slice(),
                            br#""admitted":1"#,
                            br#""attempted":1"#,
                            br#""successful":1"#,
                            br#""failed":0"#,
                            br#""elapsed":{"secs":0,"nanos":0}"#,
                        ] {
                            require_bytes(call.request.body(), expected);
                        }
                        assert_eq!(replies.counts[1], 0);
                        replies.counts[1] = 1;
                        replies.analytics.take().unwrap()
                    }
                    Role::General => panic!("General has no module transport"),
                };
                assert!(u64::try_from(reply.body_len()).unwrap() <= call.max_decoded_bytes);
                vec![BidderCallResult {
                    transport_reach: auctioneer_exchange::TransportReach::Reached,
                    result: Ok(reply),
                    elapsed: Duration::ZERO,
                }]
            }

            fn bidders(
                &self,
                calls: Vec<BidderCall>,
                deadline: AuctionDeadline,
            ) -> Vec<BidderCallResult> {
                assert!(self.clock.now_monotonic() < deadline.deadline_at);
                if calls.is_empty() {
                    return Vec::new();
                }
                assert_eq!(calls.len(), 1);
                let call = calls.into_iter().next().unwrap();
                assert_eq!(call.request.url(), "https://settings.example.test/openrtb");
                let mut replies = self.replies.lock().unwrap();
                assert_eq!(replies.counts[2], 0);
                replies.counts[2] = 1;
                vec![BidderCallResult {
                    transport_reach: auctioneer_exchange::TransportReach::Reached,
                    result: Ok(replies.bidder.take().unwrap()),
                    elapsed: Duration::ZERO,
                }]
            }
        }

        fn http_response(document: &Value, nodes: u32) -> BidderHttpResponse {
            BidderHttpResponse::new(200, Vec::new(), serde_json::to_vec(document).unwrap())
                .within_node_budget(nodes)
        }

        fn contains_bytes(bytes: &[u8], expected: &[u8]) -> bool {
            bytes
                .windows(expected.len())
                .any(|window| window == expected)
        }

        fn require_bytes(bytes: &[u8], expected: &[u8]) {
            assert!(contains_bytes(bytes, expected));
        }

        impl ModuleTransport for Transport {
            fn send_all<'host, 'task>(
                &'host self,
                role: Role,
                key: &'static str,
                calls: Vec<BidderCall>,
                cutoff: auctioneer_runtime::MonotonicInstant,
            ) -> LocalBoxFuture<'task, Batch>
            where
                'host: 'task,
                Self: 'task,
            {
                Box::pin(ready(Ok(self.module(role, key, calls, cutoff))))
            }
        }

        impl BidderFanout for Transport {
            fn send_all<'host, 'task>(
                &'host self,
                calls: Vec<BidderCall>,
                deadline: AuctionDeadline,
            ) -> LocalBoxFuture<'task, Batch>
            where
                'host: 'task,
                Self: 'task,
            {
                Box::pin(ready(Ok(self.bidders(calls, deadline))))
            }

            fn module_transport(&self) -> Option<&dyn ModuleTransport> {
                Some(self)
            }

            fn module_transport_owned(self: Arc<Self>) -> Option<Arc<dyn ModuleTransport>> {
                Some(self)
            }
        }

        // Only fixed operator categories are counted. This logger stores no text,
        // callback observations or heap-backed per-request log history.
        #[derive(Clone, Copy, Default)]
        pub(super) struct Logs {
            active: bool,
            pub(super) missing: usize,
            denied: usize,
            pub(super) other: usize,
            pub(super) started: usize,
            pub(super) acknowledged: usize,
            pub(super) uncompleted: usize,
            enrichment: usize,
            analytics_denied: usize,
            pub(super) metadata_invalid: usize,
            pub(super) timing_infeasible: usize,
            pub(super) demand_exceeded: usize,
            pub(super) host_admission: [usize; 4],
            pub(super) construction_exceeded: usize,
            pub(super) enrichment_window: [usize; 2],
            pub(super) enrichment_host_slow: usize,
            pub(super) general_engine: [usize; 5],
        }
        thread_local! { static LOGS: Cell<Logs> = const { Cell::new(Logs {
            active: false, missing: 0, denied: 0, other: 0, started: 0, acknowledged: 0, uncompleted: 0, enrichment: 0, analytics_denied: 0, metadata_invalid: 0, timing_infeasible: 0, demand_exceeded: 0, host_admission: [0; 4], construction_exceeded: 0, enrichment_window: [0; 2], enrichment_host_slow: 0, general_engine: [0; 5],
        }) }; }
        struct Logger;
        impl log::Log for Logger {
            fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
                metadata.level() <= log::Level::Info
            }
            fn log(&self, record: &log::Record<'_>) {
                if record.level() > log::Level::Info {
                    return;
                }
                LOGS.with(|slot| {
                    let mut state = slot.get();
                    if !state.active {
                        return;
                    }
                    use std::io::Write as _;
                    let mut message = std::io::Cursor::new(
                        [0_u8; "enrichment_contribution_discarded: ActivityExecutionDenied; owner=fake_enrichment_recipient".len()],
                    );
                    let complete = write!(&mut message, "{}", record.args()).is_ok();
                    let length = usize::try_from(message.position()).unwrap();
                    let text = complete.then(|| &message.get_ref()[..length]);
                    if record.level() == log::Level::Warn && record.target() == "auctioneer::modules" {
                        let exact = match text {
                            Some(b"enrichment_host_read_too_slow; owner=fake_enrichment_recipient") => Some(&mut state.enrichment_host_slow),
                            Some(b"general_engine_unavailable; stage=ProcessedAuctionRequest") => Some(&mut state.general_engine[0]),
                            Some(b"general_engine_unavailable; stage=BidderRequest") => Some(&mut state.general_engine[1]),
                            Some(b"general_engine_unavailable; stage=RawBidderResponse") => Some(&mut state.general_engine[2]),
                            Some(b"general_engine_unavailable; stage=AllProcessedBidResponses") => Some(&mut state.general_engine[3]),
                            Some(b"general_engine_unavailable; stage=AuctionResponse") => Some(&mut state.general_engine[4]),
                            _ => None,
                        };
                        if let Some(counter) = exact {
                            *counter = counter.checked_add(1).unwrap();
                        }
                    }
                    let code = text.map(|bytes| bytes.split(|byte| *byte == b';').next().unwrap());
                    let counter = match code {
                        Some(b"general_host_ceiling_unavailable") => &mut state.missing,
                        Some(b"general_host_execution_denied") => &mut state.denied,
                        Some(b"analytics_started") => &mut state.started,
                        Some(b"analytics_delivery_acknowledged") => &mut state.acknowledged,
                        Some(b"analytics_response_not_completed") => &mut state.uncompleted,
                        Some(b"analytics_recipient_denied") => &mut state.analytics_denied,
                        Some(b"general_bid_metadata_invalid") => &mut state.metadata_invalid,
                        Some(b"module_timing_infeasible") => &mut state.timing_infeasible,
                        Some(b"module_demand_exceeded") => &mut state.demand_exceeded,
                        Some(b"module_transport_unavailable") => &mut state.host_admission[0],
                        Some(b"module_analytics_host_unavailable") => &mut state.host_admission[1],
                        Some(b"module_analytics_funding_unavailable") => &mut state.host_admission[2],
                        Some(b"module_analytics_owner_mismatch") => &mut state.host_admission[3],
                        Some(b"enrichment_construction_allowance_exceeded") => &mut state.construction_exceeded,
                        Some(b"enrichment_bidder_window_unavailable") => &mut state.enrichment_window[0],
                        Some(b"enrichment_dispatch_window_unavailable") => &mut state.enrichment_window[1],
                        Some(
                            b"enrichment_contribution_discarded: HostExecutionDenied"
                            | b"enrichment_contribution_discarded: ActivityExecutionDenied"
                            | b"enrichment_contribution_discarded: ConsentExecutionDenied"
                            | b"enrichment_contribution_discarded: RecipientUnavailable"
                            | b"enrichment_contribution_discarded: RequiredAccessDenied"
                            | b"enrichment_contribution_discarded: InvalidEndpoint"
                            | b"enrichment_contribution_discarded: InvalidFacts"
                            | b"enrichment_contribution_discarded: CallbackFailed"
                            | b"enrichment_contribution_discarded: ConstructionFailed"
                            | b"enrichment_contribution_discarded: TransportFailed"
                            | b"enrichment_contribution_discarded: InvalidPatch"
                            | b"enrichment_contribution_discarded: WorkLimitExceeded"
                            | b"enrichment_contribution_discarded: StageWindowUnavailable",
                        ) => &mut state.enrichment,
                        _ if record.level() == log::Level::Warn => &mut state.other,
                        _ => return,
                    };
                    *counter = counter.checked_add(1).unwrap();
                    slot.set(state);
                });
            }
            fn flush(&self) {}
        }
        pub(super) struct LogScope;
        impl LogScope {
            pub(super) fn new() -> Self {
                static ONCE: Once = Once::new();
                static LOGGER: Logger = Logger;
                ONCE.call_once(|| {
                    log::set_logger(&LOGGER).unwrap();
                    log::set_max_level(log::LevelFilter::Info);
                });
                LOGS.with(|slot| {
                    slot.set(Logs {
                        active: true,
                        ..Logs::default()
                    })
                });
                Self
            }
            pub(super) fn counts(&self) -> Logs {
                LOGS.with(Cell::get)
            }
        }
        impl Drop for LogScope {
            fn drop(&mut self) {
                LOGS.with(|slot| slot.set(Logs::default()));
            }
        }

        struct Corpus {
            row: Row,
            request: BidRequest,
            config: AuctioneerAppConfig,
        }
        impl Corpus {
            fn new(row: Row) -> Self {
                Self {
                    row,
                    request: request(row),
                    config: config(row),
                }
            }
            fn admit(&self) -> (u16, u16) {
                assert_eq!(to_value(&self.request).unwrap(), request_literal(self.row));
                assert_eq!(
                    to_value(&self.config).unwrap(),
                    to_value(config(self.row)).unwrap()
                );
                let info = registry().get(WIRE).unwrap().0;
                assert_eq!(info.gvl_vendor_id.unwrap_or(0), 0);
                let parsed = parse_tcf_v2(
                    self.request
                        .user
                        .as_ref()
                        .unwrap()
                        .consent
                        .as_deref()
                        .unwrap(),
                )
                .unwrap();
                assert!(!parsed.vendor_consent.contains(0));
                (parsed.vendor_list_version, parsed.cmp_id)
            }
        }

        fn ownership(
            corpus: &Corpus,
            caps: &AuctionResourceInputs,
            binding: &NativeBinding<'_>,
        ) -> TcfOwnership {
            use super::finite_fixture::{
                NativeLeaf, complete_native_leaves, measure_tcf, setup_native_leaves,
                tcf_native_leaves,
            };
            use auctioneer_exchange::test_support::enrichment_layouts;
            let (version, _) = corpus.admit();
            let [(name, bytes, alignment)] = enrichment_layouts();
            let leaves = tcf_native_leaves(
                setup_native_leaves(
                    complete_native_leaves(
                        Some(binding.ip_network),
                        Some(NativeLeaf {
                            name,
                            bytes: u64::try_from(bytes).unwrap(),
                            alignment: u64::try_from(alignment).unwrap(),
                        }),
                    )
                    .unwrap(),
                )
                .unwrap(),
            )
            .unwrap();
            let request_model = to_value(&corpus.request).unwrap();
            let config_model = to_value(&corpus.config).unwrap();
            let authority_model = authority_literal(version);
            measure_tcf(
                &leaves,
                caps,
                &request_model,
                &config_model,
                &authority_model,
                u64::try_from(CONSENT.trim().len()).unwrap(),
            )
            .unwrap()
        }

        fn profile(corpus: &Corpus, binding: &NativeBinding<'_>) -> AuctionResourceProfile {
            use auctioneer_provider::catalog::{
                CatalogOwner, CatalogStorage, aggregate_catalog_costs,
            };
            binding.admit().unwrap();
            let caps =
                crate::config_funding_support::resource_inputs(CatalogResourceCosts::UNCHANGED);
            let facts = ownership(corpus, &caps, binding);
            let registry_storage = [CatalogStorage {
                identity: binding.registry_setup_storage_sha256,
                costs: CatalogResourceCosts {
                    resident_bytes: facts.registry,
                    ..CatalogResourceCosts::UNCHANGED
                },
            }];
            let storage = [CatalogStorage {
                identity: binding.context_storage_sha256,
                costs: CatalogResourceCosts {
                    resident_bytes: facts.resident,
                    initialization_bytes: facts.initialization,
                    context_per_auction_bytes: facts.context,
                    ..CatalogResourceCosts::UNCHANGED
                },
            }];
            let records = [
                binding.unchanged[0],
                binding.unchanged[1],
                QualifiedCatalogContribution {
                    storage: &registry_storage,
                    ..binding.unchanged[2]
                },
                QualifiedCatalogContribution {
                    owner: CatalogOwner::Context,
                    build: binding.catalog.build,
                    source_sha256: binding.catalog.context.source_sha256,
                    qualification_sha256: binding.catalog.context.qualification_sha256,
                    storage: &storage,
                },
            ];
            let costs = aggregate_catalog_costs(&binding.catalog, &records).unwrap();
            let inputs = crate::config_funding_support::resource_inputs(costs);
            assert_eq!(inputs.limits, caps.limits);
            assert_eq!(inputs.target, caps.target);
            assert_eq!(inputs.outbound_meta_bytes, caps.outbound_meta_bytes);
            assert_eq!(inputs.construction_costs, caps.construction_costs);
            assert_eq!(inputs.product_default_bytes, caps.product_default_bytes);
            let post = NonZeroU64::new(facts.post_egress).unwrap();
            assert!(post.get() <= inputs.limits.aux_route_peak_bytes);
            let qualified = qualify(corpus, binding, &inputs, &records, post);
            AuctionResourceProfile::new(inputs, SchemaAllowance::Disabled)
                .unwrap()
                .with_module_resources(qualified)
                .unwrap()
        }

        fn qualify(
            corpus: &Corpus,
            binding: &NativeBinding<'_>,
            caps: &AuctionResourceInputs,
            records: &[QualifiedCatalogContribution<'_>],
            post: NonZeroU64,
        ) -> QualifiedModuleResources {
            assert_eq!(records.len(), 4);
            let policy = corpus.config.modules.as_deref().unwrap();
            let demand = ModuleDemand::measure(policy).unwrap();
            let contracts = module_settings::resource_contracts();
            let envelope = ModuleResourceEnvelope {
                limits: caps.limits,
                target: caps.target,
                outbound_meta_bytes: caps.outbound_meta_bytes,
                construction_costs: caps.construction_costs,
                product_default_bytes: caps.product_default_bytes,
                maximum_sync_duration: binding.execution.maximum_sync_duration,
                maximum_stack_bytes: binding.execution.maximum_stack_bytes,
            };
            let domain = *demand.measured();
            let record = ModuleResourceRecord {
                catalog: records,
                contracts,
                envelope,
                domain,
                post_egress_peak_bytes: Some(post),
            };
            QualifiedModuleResources::try_new(
                &ModuleResourceRequirements {
                    catalog: binding.catalog,
                    contracts,
                    envelope,
                    domain,
                    post_egress_peak_bytes: Some(post),
                },
                Some(&record),
            )
            .expect("reviewed finite TCF storage record required before execution")
        }

        struct Fixture {
            profile: AuctionResourceProfile,
            row: Row,
            bindings: Vec<BidderImplementationBinding>,
            clock: Arc<FakeClock>,
            rng: SeededRng,
            transport: Arc<Transport>,
            aux_gate: Arc<AuxGate>,
            aux_work: Arc<AuxWorkBudget>,
            analytics: Arc<AnalyticsHost>,
            gvl: GvlStore,
            gcl: Gcl,
        }

        impl Fixture {
            fn new(profile: AuctionResourceProfile, row: Row) -> Self {
                block_on(ready(()));
                let limits = profile.inputs().limits;
                let clock = Arc::new(FakeClock::new(datetime!(2026-08-29 12:00 UTC)));
                let transport =
                    Arc::new(Transport::new(Arc::clone(&clock), limits.max_parsed_nodes));
                let executor: Arc<dyn PostEgressExecutor> =
                    Arc::new(super::native_script::Executor::new());
                let aux_gate = AuxGate::new(limits.aux_route_permits);
                let aux_work = Arc::new(AuxWorkBudget::new(limits.aux_route_peak_bytes));
                let transport_owner: Arc<dyn ModuleTransport> = Arc::<Transport>::clone(&transport);
                let clock_owner: Arc<dyn Clock> = Arc::<FakeClock>::clone(&clock);
                let analytics = Arc::new(AnalyticsHost::new(
                    transport_owner,
                    clock_owner,
                    Arc::clone(&aux_gate),
                    Arc::clone(&aux_work),
                    clock
                        .now_monotonic()
                        .checked_add(Duration::from_millis(31))
                        .unwrap(),
                    executor,
                ));
                let (gvl, gcl) = authorities();
                Self {
                    profile,
                    row,
                    bindings: vec![BidderImplementationBinding {
                        bidder: WIRE,
                        implementation: "fake_integer_probe",
                    }],
                    clock,
                    rng: SeededRng::new(42),
                    transport,
                    aux_gate,
                    aux_work,
                    analytics,
                    gvl,
                    gcl,
                }
            }

            fn services(&self) -> AuctionServices<'_> {
                AuctionServices {
                    resources: &self.profile,
                    product_host: auctioneer_config_data::product_host_default(),
                    product_account: auctioneer_config_data::product_account_default(),
                    bidders: registry(),
                    bidder_bindings: &self.bindings,
                    fanout: self.transport.as_ref(),
                    clock: self.clock.as_ref(),
                    rng: &self.rng,
                    gvl_store: &self.gvl,
                    gcl: &self.gcl,
                    restrictions: &self.row,
                    credentials: None,
                    analytics_host: Some(&self.analytics),
                    request_start: self.clock.now_monotonic(),
                    outer_deadline: None,
                    now: self.clock.now(),
                    debug_requested: false,
                    entry_point: EntryPoint::Auction,
                }
            }

            fn run(&self, corpus: Corpus) -> Observed {
                use auctioneer_runtime::test_support::alloc_track;
                corpus.admit();
                let before_request = to_value(&corpus.request).unwrap();
                let before_config = to_value(&corpus.config).unwrap();
                let total = self.profile.derived().auction_charges.total().unwrap();
                let ledger = Arc::new(AuctionBudget::new(total));
                let gate = AdmissionGate::new(self.profile.inputs().limits.max_concurrent_auctions);
                let funding =
                    AuctionFunding::prepay(&self.profile, &ledger, gate.try_acquire().unwrap())
                        .unwrap();
                let baseline = alloc_track::reset_peak();
                let prepared = prepare_auction(
                    &corpus.config,
                    AuctionInput::Typed {
                        request: &corpus.request,
                        headers: RequestHeaders::default(),
                    },
                    self.services(),
                    funding,
                )
                .unwrap();
                assert_eq!(to_value(&corpus.request).unwrap(), before_request);
                assert_eq!(to_value(&corpus.config).unwrap(), before_config);
                drop(corpus);
                let completed = block_on(prepared.run()).unwrap();
                let selected = completed.outcome().selected_bid(0).is_some();
                let general_rejected = completed.outcome().is_general_rejected();
                let material = completed.outcome().response_material();
                let required_warnings = material
                    .prebid_warnings
                    .iter()
                    .chain(
                        completed
                            .outcome()
                            .bidders()
                            .values()
                            .flat_map(|bundle| &bundle.warnings),
                    )
                    .filter(|warning| warning.message == "general required facts unavailable")
                    .count();
                let warnings = material
                    .prebid_warnings
                    .len()
                    .checked_add(
                        completed
                            .outcome()
                            .bidders()
                            .values()
                            .map(|bundle| bundle.warnings.len())
                            .sum::<usize>(),
                    )
                    .unwrap();
                let response = completed.into_wire_response().unwrap();
                assert!(alloc_track::peak_since(baseline) <= total);
                assert_eq!(ledger.in_use(), total);
                Observed {
                    response: Some(response),
                    selected,
                    general_rejected,
                    required_warnings,
                    warnings,
                    transport: Arc::clone(&self.transport),
                    ledger,
                    aux_gate: Arc::clone(&self.aux_gate),
                    aux_work: Arc::clone(&self.aux_work),
                }
            }
        }

        struct Observed {
            response: Option<CompletedResponse>,
            selected: bool,
            general_rejected: bool,
            required_warnings: usize,
            warnings: usize,
            transport: Arc<Transport>,
            ledger: Arc<AuctionBudget>,
            aux_gate: Arc<AuxGate>,
            aux_work: Arc<AuxWorkBudget>,
        }

        impl Observed {
            fn finish(&mut self) {
                assert_eq!(self.transport.counts()[1], 0);
                let response = self.response.as_mut().unwrap();
                response.finish(CompletionStatus::Success);
                let counts = self.transport.counts();
                response.finish(CompletionStatus::Success);
                assert_eq!(self.transport.counts(), counts);
                assert_eq!(self.aux_work.in_use(), 0);
                assert_eq!(self.aux_gate.in_use(), 0);
                drop(self.response.take().unwrap());
                assert_eq!(self.ledger.in_use(), 0);
            }

            fn fixed_rejection(&self) {
                assert!(self.general_rejected);
                let response = self.response.as_ref().unwrap().response();
                assert_eq!(response.id, "fake_module_auction");
                assert!(response.seatbid.is_empty());
                assert_eq!(response.nbr, Some(0));
                assert!(response.cur.is_empty());
                assert_eq!(self.transport.counts(), [0, 0, 0]);
            }
        }

        fn run(binding: &NativeBinding<'_>, row: Row) -> Observed {
            let corpus = Corpus::new(row);
            let profile = profile(&corpus, binding);
            Fixture::new(profile, row).run(corpus)
        }

        fn forbidden(binding: &NativeBinding<'_>, row: Row, sentinel: &'static str) {
            super::assert_recipient_factory(
                || {
                    let mut observed = run(binding, row);
                    observed.finish();
                },
                Some(sentinel),
            );
        }

        fn reader_row(probe: Probe, geo: bool, forbidden: bool) -> Row {
            Row::Reader {
                probe,
                geo,
                forbidden,
            }
        }

        fn assert_reader(
            binding: &NativeBinding<'_>,
            probe: Probe,
            geo: bool,
            reject: bool,
            skipped: bool,
        ) {
            let mut observed = run(binding, reader_row(probe, geo, false));
            assert_eq!(observed.required_warnings, usize::from(skipped));
            assert_eq!(observed.transport.counts(), [0, 0, usize::from(!reject)]);
            assert_eq!(observed.selected, !reject);
            if matches!(probe, Probe::Exact | Probe::Coarse) && reject {
                observed.fixed_rejection();
            } else {
                assert!(!observed.general_rejected);
            }
            observed.finish();
        }

        pub(super) fn gdpr(binding: &NativeBinding<'_>) {
            // Actual published fixture metadata has no bidder GVL identity; the
            // pure General local decision must not invent vendor-zero consent.
            assert_eq!(registry().get(WIRE).unwrap().0.gvl_vendor_id, None);
            assert!(
                !parse_tcf_v2(CONSENT.trim())
                    .unwrap()
                    .vendor_consent
                    .contains(0)
            );
            assert_reader(binding, Probe::Exact, true, true, false);
            assert_reader(binding, Probe::Exact, false, false, false);
        }

        pub(super) fn optional(binding: &NativeBinding<'_>) {
            assert_reader(binding, Probe::Coarse, false, true, false);
            assert_reader(binding, Probe::Coarse, true, false, false);
            for geo in [false, true] {
                forbidden(
                    binding,
                    reader_row(Probe::Coarse, geo, true),
                    "fake_general_forbidden_construction",
                );
            }
        }

        pub(super) fn required_denied(binding: &NativeBinding<'_>) {
            let mut denied = run(binding, reader_row(Probe::RequiredAlways, false, true));
            assert!(denied.selected);
            assert!(!denied.general_rejected);
            assert_eq!(denied.required_warnings, 1);
            assert_eq!(denied.transport.counts(), [0, 0, 1]);
            denied.finish();
            drop(denied);
            forbidden(
                binding,
                reader_row(Probe::RequiredAlways, true, true),
                "fake_general_forbidden_construction",
            );
            assert_reader(binding, Probe::RequiredAlways, false, false, true);
            assert_reader(binding, Probe::RequiredAlways, true, true, false);
        }

        pub(super) fn required_permitted(binding: &NativeBinding<'_>) {
            assert_reader(binding, Probe::RequiredAlways, true, true, false);
            assert_reader(binding, Probe::RequiredAlways, false, false, true);
            forbidden(
                binding,
                reader_row(Probe::RequiredAlways, true, true),
                "fake_general_forbidden_construction",
            );
        }

        pub(super) fn required_precision(binding: &NativeBinding<'_>) {
            assert_reader(binding, Probe::RequiredExact, true, true, false);
            assert_reader(binding, Probe::RequiredExact, false, false, true);
            forbidden(
                binding,
                reader_row(Probe::RequiredExact, true, true),
                "fake_general_forbidden_construction",
            );
        }

        fn sentinel(role: Role) -> &'static str {
            match role {
                Role::General => "fake_general_forbidden_construction",
                Role::Enrichment => "fake_enrichment_forbidden_construction",
                Role::Analytics => "fake_analytics_forbidden_construction",
            }
        }

        fn fetch_role(binding: &NativeBinding<'_>, role: Role) {
            forbidden(
                binding,
                Row::Fetch {
                    role,
                    allowed: true,
                    forbidden: true,
                },
                sentinel(role),
            );
            let logs = LogScope::new();
            let mut denied = run(
                binding,
                Row::Fetch {
                    role,
                    allowed: false,
                    forbidden: true,
                },
            );
            assert!(denied.selected);
            assert_eq!(denied.transport.counts(), [0, 0, 1]);
            denied.finish();
            assert_eq!(denied.transport.counts(), [0, 0, 1]);
            let recorded = logs.counts();
            assert_eq!(recorded.missing, 0);
            assert_eq!(recorded.denied, usize::from(role == Role::General));
            assert_eq!(recorded.other, 0);
            assert_eq!(recorded.enrichment, usize::from(role == Role::Enrichment));
            assert_eq!(
                recorded.analytics_denied,
                usize::from(role == Role::Analytics)
            );
            if role == Role::General {
                assert_eq!(denied.warnings, 0);
            }
            drop(denied);
            drop(logs);
            let mut permitted = run(
                binding,
                Row::Fetch {
                    role,
                    allowed: true,
                    forbidden: false,
                },
            );
            if role == Role::General {
                permitted.fixed_rejection();
            } else {
                assert!(permitted.selected);
                assert_eq!(permitted.transport.counts()[2], 1);
            }
            permitted.finish();
            assert_eq!(
                permitted.transport.counts(),
                match role {
                    Role::General => [0, 0, 0],
                    Role::Enrichment => [1, 0, 1],
                    Role::Analytics => [0, 1, 1],
                }
            );
        }

        fn optional_recipients(binding: &NativeBinding<'_>) {
            for (role, row, forbidden_row) in [
                (
                    Role::Enrichment,
                    Row::OptionalEnrichment { forbidden: false },
                    Row::OptionalEnrichment { forbidden: true },
                ),
                (
                    Role::Analytics,
                    Row::OptionalAnalytics { forbidden: false },
                    Row::OptionalAnalytics { forbidden: true },
                ),
            ] {
                // SF1 is absent and ID/exact-geo ceilings are false, but neither
                // fixed declaration makes those data grants mandatory for work.
                forbidden(binding, forbidden_row, sentinel(role));
                let mut observed = run(binding, row);
                assert!(observed.selected);
                observed.finish();
                assert_eq!(
                    observed.transport.counts(),
                    if role == Role::Enrichment {
                        [1, 0, 1]
                    } else {
                        [0, 1, 1]
                    }
                );
            }
        }

        pub(super) fn fetch(binding: &NativeBinding<'_>) {
            for role in [Role::General, Role::Enrichment, Role::Analytics] {
                fetch_role(binding, role);
            }
            optional_recipients(binding);
        }

        pub(super) fn missing(binding: &NativeBinding<'_>) {
            for reversed in [false, true] {
                forbidden(
                    binding,
                    Row::Missing {
                        reversed,
                        available: true,
                    },
                    sentinel(Role::General),
                );
                let logs = LogScope::new();
                let mut observed = run(
                    binding,
                    Row::Missing {
                        reversed,
                        available: false,
                    },
                );
                observed.fixed_rejection();
                assert_eq!(observed.warnings, 0);
                observed.finish();
                let recorded = logs.counts();
                assert_eq!(recorded.missing, 1);
                assert_eq!(recorded.denied, 0);
                assert_eq!(recorded.other, 0);
            }
        }

        #[derive(Clone, Copy)]
        enum Gate {
            Ids,
            Sf1,
            ReaderSkip,
        }

        fn analytics_row(gate: Gate, allowed: bool, forbidden: bool) -> Row {
            match gate {
                Gate::Ids => Row::Ids { allowed, forbidden },
                Gate::Sf1 => Row::Sf1 { allowed, forbidden },
                Gate::ReaderSkip => Row::ReaderSkip {
                    fetch: !allowed,
                    forbidden,
                },
            }
        }

        fn analytics_pair(binding: &NativeBinding<'_>, gate: Gate) {
            forbidden(
                binding,
                analytics_row(gate, true, true),
                sentinel(Role::Analytics),
            );
            let mut denied = run(binding, analytics_row(gate, false, true));
            assert!(denied.selected);
            assert_eq!(denied.transport.counts(), [1, 0, 1]);
            denied.finish();
            assert_eq!(denied.transport.counts(), [1, 0, 1]);
            drop(denied);
            for allowed in [false, true] {
                let mut observed = run(binding, analytics_row(gate, allowed, false));
                assert!(observed.selected);
                assert_eq!(observed.transport.counts(), [1, 0, 1]);
                observed.finish();
                assert_eq!(observed.transport.counts(), [1, usize::from(allowed), 1]);
            }
        }

        pub(super) fn ids(binding: &NativeBinding<'_>) {
            analytics_pair(binding, Gate::Ids);
        }
        pub(super) fn sf1(binding: &NativeBinding<'_>) {
            analytics_pair(binding, Gate::Sf1);
        }
        pub(super) fn skipped(binding: &NativeBinding<'_>) {
            analytics_pair(binding, Gate::ReaderSkip);
        }
    }

    #[test]
    fn local_general_gdpr_without_bidder_consent_reads_exact() {
        finite_live::native_case(finite_tcf::gdpr);
    }
    #[test]
    fn local_general_optional_exact_observed_coarse() {
        finite_live::native_case(finite_tcf::optional);
    }
    #[test]
    fn local_general_required_exact_denial_skips_always() {
        finite_live::native_case(finite_tcf::required_denied);
    }
    #[test]
    fn local_general_required_exact_permitted_runs_always() {
        finite_live::native_case(finite_tcf::required_permitted);
    }
    #[test]
    fn local_general_required_exact_precision_predicate_rejects() {
        finite_live::native_case(finite_tcf::required_precision);
    }
    #[test]
    fn module_host_fetch_controls_same_programs() {
        finite_live::native_case(finite_tcf::fetch);
    }
    #[test]
    fn general_host_mixed_denied_missing_prefers_unavailable() {
        finite_live::native_case(finite_tcf::missing);
    }
    #[test]
    fn analytics_recipient_id_ceiling_controls_summary() {
        finite_live::native_case(finite_tcf::ids);
    }
    #[test]
    fn analytics_derived_sf1_optin_controls_summary() {
        finite_live::native_case(finite_tcf::sf1);
    }
    #[test]
    fn analytics_host_skipped_reader_leaves_read_union() {
        finite_live::native_case(finite_tcf::skipped);
    }

    fn recipient_registrations() -> (
        &'static EnrichmentRegistration,
        &'static AnalyticsRegistration,
    ) {
        let enrichment_binding = enrichment::registrations()
            .iter()
            .find(|owner| owner.key == "fake_enrichment_recipient");
        let analytics_binding = analytics::registrations()
            .iter()
            .find(|owner| owner.key == "fake_analytics_recipient");
        assert_eq!(
            (enrichment_binding.is_some(), analytics_binding.is_some()),
            (true, true)
        );
        let enrichment =
            enrichment_binding.expect("the copied catalog must discover the enrichment recipient");
        let analytics =
            analytics_binding.expect("the copied catalog must discover the analytics recipient");
        assert_eq!(
            (enrichment.key, enrichment.resource_contract),
            ("fake_enrichment_recipient", "fake_enrichment_contract")
        );
        assert_eq!(
            (analytics.key, analytics.resource_contract),
            ("fake_analytics_recipient", "fake_analytics_contract")
        );
        assert_eq!(
            to_value(&enrichment.data_access).unwrap(),
            json!({"ufpd": "omit", "precise_geo": "omit", "transaction_ids": "omit"})
        );
        assert_eq!(
            to_value(&analytics.data_access).unwrap(),
            json!({"ufpd": "optional", "precise_geo": "optional", "transaction_ids": "omit"})
        );
        for recipient in [enrichment.recipient, analytics.recipient] {
            assert_eq!(recipient.vendor_id, 8);
            assert_eq!(recipient.purposes, [1]);
            assert!(recipient.legitimate_interests.is_empty());
            assert_eq!(recipient.special_features, [1]);
        }
        (enrichment, analytics)
    }

    fn recipient_document(enrichment_forbidden: bool, analytics_forbidden: bool) -> Value {
        json!({
            "enrichment": ["fake_enrichment_recipient"],
            "analytics": ["fake_analytics_recipient"],
            "request_timing": {
                "minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64
            },
            "analytics_timing": {"total_lifetime_ms": 31_u64},
            "enrichment_settings": {"fake_enrichment_recipient": {"settings": {
                "endpoint": ENRICHMENT_ENDPOINT, "forbid_construction": enrichment_forbidden
            }}},
            "analytics_settings": {"fake_analytics_recipient": {"settings": {
                "endpoint": ANALYTICS_ENDPOINT, "forbid_construction": analytics_forbidden
            }}}
        })
    }

    struct RecipientDestination<'endpoint>(ConfiguredEndpoint<'endpoint>);

    impl ModuleEndpointValidator for RecipientDestination<'_> {
        fn validate(&self, url: &url::Url) -> Result<(), EndpointRejectReason> {
            if url.as_str() == self.0.as_str() {
                Ok(())
            } else {
                Err(EndpointRejectReason::AuthorityMismatch)
            }
        }
    }

    fn assert_recipient_wire(outcome: &SinkOutcome, endpoint: &str, expected: &Value) {
        assert!(outcome.errors.is_empty());
        assert!(outcome.diagnostics.is_empty());
        assert_eq!(outcome.suppressed_error_count, 0);
        assert_eq!(outcome.rejected_call_count, 0);
        assert_eq!(outcome.accepted.len(), 1);
        let request = &outcome.accepted[0];
        assert_eq!(request.url(), endpoint);
        assert_eq!(request.method(), "POST");
        assert_eq!(
            request.headers().collect::<Vec<_>>(),
            [("Content-Type", "application/json")]
        );
        assert!(request.covered_imp_ids().next().is_none());
        assert!(!request.body().is_empty());
        assert_eq!(
            &serde_json::from_slice::<Value>(request.body()).unwrap(),
            expected
        );
    }

    fn recipient_response(id: &str) -> BidderHttpResponse {
        BidderHttpResponse::new(200, vec![], serde_json::to_vec(&json!({"id": id})).unwrap())
            .within_node_budget(16)
    }

    fn assert_enrichment_wire(owner: &EnrichmentRegistration, retained: &RuntimeModuleSettings) {
        let view = retained.as_view();
        let endpoint = (owner.endpoint)(view.enrichment).unwrap();
        assert_eq!(endpoint.as_str(), ENRICHMENT_ENDPOINT);
        let destination = RecipientDestination(endpoint);
        let provider = (owner.factory)(view.enrichment);
        let remaining = Duration::from_millis(19);
        let budget = CallBudget::new(1);
        let mut sink =
            ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &destination);
        assert_eq!(
            provider.make_requests(
                &ContextualFacts {
                    site_domain: Some("publisher.example"),
                    content_context: Some(ContentContext::Text),
                },
                remaining,
                &mut sink.as_sink()
            ),
            Ok(())
        );
        assert_eq!(sink.accepted_count(), 1);
        assert_eq!(budget.remaining(), 0);
        assert_recipient_wire(
            &sink.into_outcome(),
            ENRICHMENT_ENDPOINT,
            &json!({"site_domain": "publisher.example", "content_context": 5_i64}),
        );
        for (code, context) in [("1", ContentContext::Video), ("5", ContentContext::Text)] {
            let response = recipient_response(code);
            assert_eq!(
                provider.make_patch(&response, remaining),
                Ok(ContextualPatch {
                    site_content_context: Some(context)
                })
            );
            assert_eq!(
                provider.make_patch(&response, remaining),
                Err(ModuleError::InvalidResponse)
            );
            assert!(response.parse_bid_response().is_err());
        }
        assert_eq!(
            provider.make_patch(&recipient_response("0"), remaining),
            Err(ModuleError::InvalidResponse)
        );
    }

    fn assert_analytics_wire(owner: &AnalyticsRegistration, retained: &RuntimeModuleSettings) {
        let view = retained.as_view();
        let endpoint = (owner.endpoint)(view.analytics).unwrap();
        assert_eq!(endpoint.as_str(), ANALYTICS_ENDPOINT);
        let destination = RecipientDestination(endpoint);
        let provider = (owner.factory)(view.analytics);
        let remaining = Duration::from_millis(19);
        let summary = AnalyticsSummary::new(
            AnalyticsOutcome::Bids,
            5,
            3,
            3,
            2,
            Duration::from_millis(17),
        )
        .unwrap();
        let budget = CallBudget::new(1);
        let mut sink =
            ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &destination);
        assert_eq!(
            provider.make_requests(&summary, remaining, &mut sink.as_sink()),
            Ok(())
        );
        assert_eq!(sink.accepted_count(), 1);
        assert_eq!(budget.remaining(), 0);
        assert_recipient_wire(
            &sink.into_outcome(),
            ANALYTICS_ENDPOINT,
            &json!({"outcome": "bids", "admitted": 5_u32, "attempted": 3_u32,
                "successful": 3_u32, "failed": 2_u32,
                "elapsed": {"secs": 0_u64, "nanos": 17_000_000_u32}}),
        );
        let response = recipient_response("delivered");
        assert_eq!(provider.read_status(&response, remaining), Ok(()));
        assert_eq!(
            provider.read_status(&response, remaining),
            Err(ModuleError::InvalidResponse)
        );
        assert!(response.parse_bid_response().is_err());
        assert_eq!(
            provider.read_status(&recipient_response("rejected"), remaining),
            Err(ModuleError::InvalidResponse)
        );
    }

    fn assert_recipient_factory(construct: impl FnOnce(), expected: Option<&str>) {
        let result = catch_unwind(AssertUnwindSafe(construct));
        if let Some(sentinel) = expected {
            let payload = result.expect_err("the selected canonical factory must refuse");
            assert_eq!(payload.downcast_ref::<&str>().copied(), Some(sentinel));
        } else {
            assert!(
                result.is_ok(),
                "the permitted role must construct and emit its wire output"
            );
        }
    }

    fn assert_recipient_endpoint_requiredness() {
        for (list, section, key, endpoint) in [
            (
                "enrichment",
                "enrichment_settings",
                "fake_enrichment_recipient",
                ENRICHMENT_ENDPOINT,
            ),
            (
                "analytics",
                "analytics_settings",
                "fake_analytics_recipient",
                ANALYTICS_ENDPOINT,
            ),
        ] {
            let mut document = recipient_document(true, true);
            let removed = document[section][key]["settings"]
                .as_object_mut()
                .unwrap()
                .remove("endpoint");
            assert_eq!(removed, Some(json!(endpoint)));
            let active: ModulePolicy = serde_json::from_value(document.clone()).unwrap();
            active.validate().unwrap();
            assert_eq!(
                validate_config(&active),
                Err(ModuleConfigError {
                    field: "endpoint",
                    reason: "required"
                })
            );
            document[list] = json!([]);
            let inactive: ModulePolicy = serde_json::from_value(document).unwrap();
            inactive.validate().unwrap();
            validate_config(&inactive).unwrap();
        }
    }

    fn assert_canonical_endpoint_wire(
        role: Role,
        policy: &ModulePolicy,
        expected_endpoint: &str,
        enrichment: &EnrichmentRegistration,
        analytics: &AnalyticsRegistration,
    ) {
        let retained = RuntimeModuleSettings::project(policy);
        let view = retained.as_view();
        let remaining = Duration::from_millis(19);
        match role {
            Role::Enrichment => {
                let endpoint = (enrichment.endpoint)(view.enrichment).unwrap();
                assert_eq!(endpoint.as_str(), expected_endpoint);
                let destination = RecipientDestination(endpoint);
                let provider = (enrichment.factory)(view.enrichment);
                let budget = CallBudget::new(1);
                let mut sink =
                    ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &destination);
                provider
                    .make_requests(
                        &ContextualFacts {
                            site_domain: Some("publisher.example"),
                            content_context: Some(ContentContext::Text),
                        },
                        remaining,
                        &mut sink.as_sink(),
                    )
                    .unwrap();
                assert_eq!(budget.remaining(), 0);
                assert_recipient_wire(
                    &sink.into_outcome(),
                    expected_endpoint,
                    &json!({
                        "site_domain": "publisher.example", "content_context": 5_i64
                    }),
                );
            }
            Role::Analytics => {
                let endpoint = (analytics.endpoint)(view.analytics).unwrap();
                assert_eq!(endpoint.as_str(), expected_endpoint);
                let destination = RecipientDestination(endpoint);
                let provider = (analytics.factory)(view.analytics);
                let budget = CallBudget::new(1);
                let mut sink =
                    ModuleRequestConstruction::new(SinkLimits::new(1024, 1), &budget, &destination);
                let summary = AnalyticsSummary::new(
                    AnalyticsOutcome::Bids,
                    5,
                    3,
                    3,
                    2,
                    Duration::from_millis(17),
                )
                .unwrap();
                provider
                    .make_requests(&summary, remaining, &mut sink.as_sink())
                    .unwrap();
                assert_eq!(budget.remaining(), 0);
                assert_recipient_wire(
                    &sink.into_outcome(),
                    expected_endpoint,
                    &json!({
                        "outcome": "bids", "admitted": 5_u32, "attempted": 3_u32,
                        "successful": 3_u32, "failed": 2_u32,
                        "elapsed": {"secs": 0_u64, "nanos": 17_000_000_u32}
                    }),
                );
            }
            Role::General => panic!("General has no recipient transport"),
        }
    }

    fn assert_endpoint_form(
        role: Role,
        noncanonical: &str,
        canonical: &str,
        enrichment: &EnrichmentRegistration,
        analytics: &AnalyticsRegistration,
    ) {
        let (list, section, key, error_field) = match role {
            Role::Enrichment => (
                "enrichment",
                "enrichment_settings",
                "fake_enrichment_recipient",
                "modules.enrichment",
            ),
            Role::Analytics => (
                "analytics",
                "analytics_settings",
                "fake_analytics_recipient",
                "modules.analytics",
            ),
            Role::General => panic!("General has no recipient endpoint"),
        };
        let bidder_literal = ConfiguredEndpoint::new(noncanonical).unwrap();
        assert_eq!(bidder_literal.as_str(), noncanonical);
        let mut document = recipient_document(true, true);
        document["enrichment"] = json!([]);
        document["analytics"] = json!([]);
        document[section][key]["settings"]["endpoint"] = json!(noncanonical);
        let inactive: ModulePolicy = serde_json::from_value(document.clone()).unwrap();
        inactive.validate().unwrap();
        validate_config(&inactive).unwrap();
        document[list] = json!([key]);
        let active: ModulePolicy = serde_json::from_value(document.clone()).unwrap();
        active.validate().unwrap();
        let before = to_value(&active).unwrap();
        assert_eq!(
            validate_config(&active),
            Err(ModuleConfigError {
                field: error_field,
                reason: "noncanonical_endpoint"
            })
        );
        assert_eq!(to_value(&active).unwrap(), before);
        document[section][key]["settings"]["endpoint"] = json!(canonical);
        document[section][key]["settings"]["forbid_construction"] = json!(false);
        let accepted: ModulePolicy = serde_json::from_value(document).unwrap();
        accepted.validate().unwrap();
        validate_config(&accepted).unwrap();
        assert_eq!(
            to_value(&accepted).unwrap()[section][key]["settings"]["endpoint"],
            json!(canonical)
        );
        assert_canonical_endpoint_wire(role, &accepted, canonical, enrichment, analytics);
    }

    fn assert_recipient_endpoint_canonicality(
        enrichment: &EnrichmentRegistration,
        analytics: &AnalyticsRegistration,
    ) {
        for role in [Role::Enrichment, Role::Analytics] {
            for (noncanonical, canonical) in [
                (
                    "https://recipient.example.test",
                    "https://recipient.example.test/",
                ),
                (
                    "https://recipient.example.test:443/",
                    "https://recipient.example.test/",
                ),
                (
                    "HTTPS://recipient.example.test/Context?q=One",
                    "https://recipient.example.test/Context?q=One",
                ),
                (
                    "https://RECIPIENT.example.test/context?q=1",
                    "https://recipient.example.test/context?q=1",
                ),
                (
                    "HTTPS://RECIPIENT.example.test/context?q=1",
                    "https://recipient.example.test/context?q=1",
                ),
            ] {
                assert_endpoint_form(role, noncanonical, canonical, enrichment, analytics);
            }
        }
    }

    #[test]
    fn generated_recipient_factories_preserve_typed_settings_and_nonempty_wire_outputs() {
        let (enrichment, analytics) = recipient_registrations();
        let retained = {
            let policy: ModulePolicy =
                serde_json::from_value(recipient_document(false, false)).unwrap();
            policy.validate().unwrap();
            validate_config(&policy).unwrap();
            let before = to_value(&policy).unwrap();
            let retained = RuntimeModuleSettings::project(&policy);
            assert_eq!(to_value(&policy).unwrap(), before);
            retained
        };
        let view = retained.as_view();
        assert!(view.general.is_none());
        assert_eq!(
            to_value(view.enrichment.unwrap()).unwrap(),
            json!({"fake_enrichment_recipient": {"settings": {
                "endpoint": ENRICHMENT_ENDPOINT, "forbid_construction": false
            }}})
        );
        assert_eq!(
            to_value(view.analytics.unwrap()).unwrap(),
            json!({"fake_analytics_recipient": {"settings": {
                "endpoint": ANALYTICS_ENDPOINT, "forbid_construction": false
            }}})
        );
        assert_enrichment_wire(enrichment, &retained);
        assert_analytics_wire(analytics, &retained);
    }

    #[test]
    fn generated_recipient_validation_and_forbidden_factories_remain_role_local() {
        let (enrichment, analytics) = recipient_registrations();
        assert_recipient_endpoint_requiredness();
        let mut inactive = recipient_document(true, true);
        inactive["enrichment"] = json!([]);
        inactive["analytics"] = json!([]);
        let inactive_policy: ModulePolicy = serde_json::from_value(inactive.clone()).unwrap();
        inactive_policy.validate().unwrap();
        validate_config(&inactive_policy).unwrap();
        for (section, key) in [
            ("enrichment_settings", "fake_enrichment_recipient"),
            ("analytics_settings", "fake_analytics_recipient"),
        ] {
            let mut invalid = inactive.clone();
            invalid[section][key]["settings"]["endpoint"] =
                json!("https://canary@recipient.example.test/private");
            let invalid_policy: ModulePolicy = serde_json::from_value(invalid).unwrap();
            invalid_policy.validate().unwrap();
            assert_eq!(
                validate_config(&invalid_policy),
                Err(ModuleConfigError {
                    field: "endpoint",
                    reason: "invalid_endpoint"
                })
            );
        }
        for enrichment_forbidden in [false, true] {
            for analytics_forbidden in [false, true] {
                let retained = {
                    let selected_policy: ModulePolicy = serde_json::from_value(recipient_document(
                        enrichment_forbidden,
                        analytics_forbidden,
                    ))
                    .unwrap();
                    selected_policy.validate().unwrap();
                    validate_config(&selected_policy).unwrap();
                    RuntimeModuleSettings::project(&selected_policy)
                };
                assert_recipient_factory(
                    || assert_enrichment_wire(enrichment, &retained),
                    enrichment_forbidden.then_some("fake_enrichment_forbidden_construction"),
                );
                assert_recipient_factory(
                    || assert_analytics_wire(analytics, &retained),
                    analytics_forbidden.then_some("fake_analytics_forbidden_construction"),
                );
            }
        }
        assert_recipient_endpoint_canonicality(enrichment, analytics);
    }

    fn policy_document() -> Value {
        json!({
            "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
            "general_settings": {
                "fake_general_reader": {"settings": {
                    "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                    "extra_note": "fake_owned_reference", "forbid_factory": true
                }},
                "fake_general_writer": {"settings": {
                    "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                    "forbid_factory": true
                }},
                "fake_general_receiver_writer": {"settings": {
                    "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                    "forbid_factory": true
                }}
            }
        })
    }

    fn projection_cases() -> [(Value, u64, Value); 3] {
        [
            (
                json!({
                    "processed_auction_request": ["fake_general_writer"],
                    "bidder_request": ["fake_general_reader"]
                }),
                115,
                json!({
                    "fake_general_reader": {"settings": {
                        "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                        "extra_note": "fake_owned_reference", "forbid_factory": true
                    }},
                    "fake_general_writer": {"settings": {
                        "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (
                json!({"bidder_request": ["fake_general_receiver_writer"]}),
                39,
                json!({
                    "fake_general_receiver_writer": {"settings": {
                        "threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                        "forbid_factory": true
                    }}
                }),
            ),
            (json!({}), 0, json!({})),
        ]
    }

    const ADMISSION_CONTRACTS: [ModuleContract<'static>; 2] = [
        ModuleContract {
            role: Role::General,
            key: "fake_general_reader",
            resource_contract: "fake_general_contract",
        },
        ModuleContract {
            role: Role::General,
            key: "fake_general_writer",
            resource_contract: "fake_general_contract",
        },
    ];

    fn admission_domain() -> ModuleApplicabilityDomain {
        ModuleApplicabilityDomain {
            settings_data_bytes: 115,
            settings_list_cells: 3,
            active_owners: 2,
            general_stage_entries: GeneralStageCounts {
                processed_auction_request: 1,
                bidder_request: 1,
                raw_bidder_response: 0,
                all_processed_bid_responses: 0,
                auction_response: 0,
            },
        }
    }

    // Fictional matcher identities, never installed into an executable profile.
    fn matching_general_qualification(
        domain: ModuleApplicabilityDomain,
        context_bytes: u64,
    ) -> QualifiedModuleResources {
        let catalog = CatalogRequirements {
            build: CatalogBuildIdentity {
                target_abi: "fake-generated-general-matcher",
                features_sha256: [1; 32],
                toolchain_sha256: [2; 32],
                lock_sha256: [3; 32],
            },
            metadata: CatalogRequirement {
                source_sha256: [11; 32],
                qualification_sha256: [12; 32],
            },
            validators: CatalogRequirement {
                source_sha256: [21; 32],
                qualification_sha256: [22; 32],
            },
            registry: CatalogRequirement {
                source_sha256: [31; 32],
                qualification_sha256: [32; 32],
            },
            context: CatalogRequirement {
                source_sha256: [41; 32],
                qualification_sha256: [42; 32],
            },
        };
        let profile = auctioneer_core::test_support::boot_parity_fixture::profile_for_adapter(
            "unequal_explicit_caps",
            "axum",
        );
        let envelope = ModuleResourceEnvelope {
            limits: profile.limits,
            target: profile.target,
            outbound_meta_bytes: profile.outbound_meta_bytes,
            construction_costs: profile.construction_costs,
            product_default_bytes: 271,
            maximum_sync_duration: Duration::from_micros(37),
            maximum_stack_bytes: 41,
        };
        let storage = [CatalogStorage {
            identity: [51; 32],
            costs: CatalogResourceCosts {
                context_per_auction_bytes: context_bytes,
                ..CatalogResourceCosts::UNCHANGED
            },
        }];
        let records = [
            (CatalogOwner::Metadata, catalog.metadata, &[][..]),
            (CatalogOwner::Validators, catalog.validators, &[][..]),
            (CatalogOwner::Registry, catalog.registry, &[][..]),
            (CatalogOwner::Context, catalog.context, &storage[..]),
        ]
        .map(|(owner, required, storage)| QualifiedCatalogContribution {
            owner,
            build: catalog.build,
            source_sha256: required.source_sha256,
            qualification_sha256: required.qualification_sha256,
            storage,
        });
        QualifiedModuleResources::try_new(
            &ModuleResourceRequirements {
                catalog,
                contracts: &ADMISSION_CONTRACTS,
                envelope,
                domain,
                post_egress_peak_bytes: None,
            },
            Some(&ModuleResourceRecord {
                catalog: &records,
                contracts: &ADMISSION_CONTRACTS,
                envelope,
                domain,
                post_egress_peak_bytes: None,
            }),
        )
        .expect("matching-only records must bind to the generated General contracts")
    }

    fn assert_public_linked_demand_admission() {
        let mut document = policy_document();
        document["general"] = json!({
            "processed_auction_request": ["fake_general_writer"],
            "bidder_request": ["fake_general_reader"]
        });
        let policy: ModulePolicy = serde_json::from_value(document).unwrap();
        policy.validate().unwrap();
        validate_config(&policy).unwrap();
        let before = to_value(&policy).unwrap();
        let demand = ModuleDemand::measure(&policy).unwrap();
        let domain = admission_domain();
        assert_eq!(*demand.measured(), domain);
        let smaller_domain = ModuleApplicabilityDomain {
            settings_data_bytes: 114,
            ..domain
        };
        for (qualified_domain, context_bytes, expected) in [
            (domain, 115, Ok(())),
            (
                smaller_domain,
                115,
                Err(ModuleResourceError::DemandExceeded),
            ),
            (domain, 114, Err(ModuleResourceError::DemandExceeded)),
        ] {
            let qualified = matching_general_qualification(qualified_domain, context_bytes);
            assert_eq!(qualified.domain(), &qualified_domain);
            assert_eq!(
                qualified.catalog_costs().context_per_auction_bytes,
                context_bytes
            );
            for contract in &ADMISSION_CONTRACTS {
                assert!(qualified.covers(contract.role, contract.key, contract.resource_contract));
            }
            assert_eq!(qualified.admit_demand(&demand), expected);
            assert_eq!(to_value(&policy).unwrap(), before);
        }
    }

    #[test]
    fn projected_general_settings_outlive_authoring_policy_and_prune_unselected_owners() {
        assert_catalog_membership();
        assert_eq!(
            size_of::<String>(),
            24,
            "this existing child is a native layout consumer"
        );
        for (selection, bytes, expected) in projection_cases() {
            let owned = {
                let mut document = policy_document();
                document["general"] = selection;
                let policy: ModulePolicy = serde_json::from_value(document).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                let before = to_value(&policy).unwrap();
                for (name, threshold) in [
                    ("fake_general_reader", 7_i64),
                    ("fake_general_writer", 13),
                    ("fake_general_receiver_writer", 99),
                ] {
                    assert_eq!(
                        before["general_settings"][name]["settings"]["threshold"],
                        json!(threshold)
                    );
                }
                assert_eq!(
                    RuntimeModuleSettings::projected_data_bytes(&policy),
                    Some(bytes)
                );
                let retained = RuntimeModuleSettings::project(&policy);
                assert_eq!(to_value(&policy).unwrap(), before);
                retained
            };
            let view = owned.as_view();
            assert!(view.enrichment.is_none());
            assert!(view.analytics.is_none());
            assert_eq!(
                to_value(view.general.expect("supplied role must be owned")).unwrap(),
                expected,
            );
        }
        assert_public_linked_demand_admission();
    }

    fn assert_checked_plan_order(plan: &GeneralPlan) {
        for (stage, expected) in [
            (
                GeneralStage::ProcessedAuctionRequest,
                &["fake_general_writer", "fake_general_reader"][..],
            ),
            (
                GeneralStage::BidderRequest,
                &["fake_general_reader", "fake_general_writer"][..],
            ),
            (
                GeneralStage::RawBidderResponse,
                &["fake_general_writer"][..],
            ),
            (
                GeneralStage::AllProcessedBidResponses,
                &["fake_general_writer"][..],
            ),
            (GeneralStage::AuctionResponse, &["fake_general_writer"][..]),
        ] {
            assert_eq!(
                plan.for_stage(stage)
                    .iter()
                    .map(|owner| owner.key)
                    .collect::<Vec<_>>(),
                expected,
                "operator order at {stage:?}",
            );
        }
    }

    fn assert_checked_plan_settings(retained: &RuntimeModuleSettings) {
        let view = retained.as_view();
        assert!(view.enrichment.is_none());
        assert!(view.analytics.is_none());
        assert_eq!(
            to_value(
                view.general
                    .expect("selected General settings remain owned")
            )
            .unwrap(),
            json!({
                "fake_general_reader": {"settings": {
                    "threshold": 7_i64, "label": "reader", "tokens": ["one", "two"],
                    "extra_note": "fake_owned_reference", "forbid_factory": false,
                    "receiver_action": "reject"
                }},
                "fake_general_writer": {"settings": {
                    "threshold": 13_i64, "label": "writer", "tokens": ["three"],
                    "forbid_factory": false, "receiver_action": "block_receiver_name"
                }}
            }),
        );
    }

    fn assert_checked_plan_factories(plan: &GeneralPlan, retained: &RuntimeModuleSettings) {
        for (owner, (expected, blocks)) in plan.for_stage(GeneralStage::BidderRequest).iter().zip([
            (ReceiverDecision::RejectReceiver, &[][..]),
            (ReceiverDecision::Continue, &["fake_wire_leaf"][..]),
        ]) {
            let module = (owner.factory)(retained.as_view().general);
            let mut actions = Proposals::default();
            assert_eq!(
                module.bidder_request(
                    &BidderFacts {
                        receiver: receiver(),
                        root: root(),
                        impressions: &[],
                        data: None,
                    },
                    &mut actions,
                ),
                Ok(expected),
                "selected factory for {}",
                owner.key,
            );
            assert_eq!(
                actions.blocks.as_slice(),
                blocks,
                "selected program for {}",
                owner.key
            );
        }
    }

    fn assert_native_fixture_inputs() {
        let inputs = crate::config_funding::resource_inputs(CatalogResourceCosts::UNCHANGED);
        let caps = edgezero_core::config_store::ConfigExtractionLimits::default();
        assert_eq!(
            inputs.limits.max_runtime_config_bytes,
            caps.max_backend_bytes
        );
        assert_eq!(
            inputs.limits.max_runtime_config_blob_bytes,
            caps.max_blob_bytes
        );
        assert_eq!(inputs.limits.max_config_json_nodes, caps.max_json_nodes);
        assert_eq!(inputs.product_default_bytes, 1_447);
        assert_eq!(
            inputs.construction_costs,
            auctioneer_core::auction::audit::construction_costs()
        );
        assert_eq!(
            inputs.outbound_meta_bytes,
            auctioneer_provider::outbound_meta_bytes(inputs.limits.max_impressions_per_auction)
        );
        assert_eq!(inputs.catalog_costs, CatalogResourceCosts::UNCHANGED);
    }

    #[test]
    fn auction_plan_retains_checked_general_order_and_selected_settings_after_policy_drop() {
        assert_catalog_membership();
        let (plan, retained, stage_storage) = {
            let mut document = policy_document();
            document["general"] = json!({
                "processed_auction_request": ["fake_general_writer", "fake_general_reader"],
                "bidder_request": ["fake_general_reader", "fake_general_writer"],
                "raw_bidder_response": ["fake_general_writer"],
                "all_processed_bid_responses": ["fake_general_writer"],
                "auction_response": ["fake_general_writer"]
            });
            for (name, action) in [
                ("fake_general_reader", "reject"),
                ("fake_general_writer", "block_receiver_name"),
            ] {
                document["general_settings"][name]["settings"]["forbid_factory"] = json!(false);
                document["general_settings"][name]["settings"]["receiver_action"] = json!(action);
            }
            let policy: ModulePolicy = serde_json::from_value(document).unwrap();
            policy.validate().unwrap();
            validate_config(&policy).unwrap();
            let before = to_value(&policy).unwrap();
            assert_eq!(
                before["general_settings"]["fake_general_receiver_writer"]["settings"],
                json!({"threshold": 99_i64, "label": "unused", "tokens": ["discarded"],
                    "forbid_factory": true}),
            );
            let checked = GeneralPlan::try_new(&policy.general, general::registrations()).unwrap();
            assert_checked_plan_order(&checked);
            let stage_storage = [
                GeneralStage::ProcessedAuctionRequest,
                GeneralStage::BidderRequest,
                GeneralStage::RawBidderResponse,
                GeneralStage::AllProcessedBidResponses,
                GeneralStage::AuctionResponse,
            ]
            .map(|stage| (stage, checked.for_stage(stage).as_ptr()));
            let retained = RuntimeModuleSettings::project(&policy);
            let plan = AuctionPlan::new(
                ResolvedAliases::empty(),
                BTreeSet::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            )
            .with_general_plan(checked);
            assert_eq!(to_value(&policy).unwrap(), before);
            (plan, retained, stage_storage)
        };
        assert_checked_plan_settings(&retained);
        let general = plan
            .general_plan()
            .expect("AuctionPlan must retain the moved checked plan");
        assert_checked_plan_order(general);
        for (stage, original_storage) in stage_storage {
            assert!(
                ptr::eq(general.for_stage(stage).as_ptr(), original_storage),
                "move, not clone at {stage:?}"
            );
        }
        assert_checked_plan_factories(general, &retained);
        assert_native_fixture_inputs();
    }

    // These record the generated factory's proposals, not engine admission or
    // commit. Live controller tests must still validate and fund every proposal.
    #[derive(Default)]
    struct Proposals {
        blocks: Vec<String>,
        kept: Vec<usize>,
        removed: Vec<usize>,
    }

    impl Proposals {
        fn blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            let BlockingAddition::AdvertiserDomains(names) = change else {
                return Err(GeneralError::InvalidAction);
            };
            self.blocks
                .extend(names.iter().map(|name| (*name).to_owned()));
            Ok(())
        }
    }

    impl ProcessedActions for Proposals {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.blocking(change)
        }
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
        }
    }

    impl BidderActions for Proposals {
        fn add_blocking(&mut self, change: BlockingAddition<'_>) -> Result<(), GeneralError> {
            self.blocking(change)
        }
    }

    impl RawResponseActions for Proposals {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
        }
    }

    impl AggregateActions for Proposals {
        fn restrict_to(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.kept.extend_from_slice(indices);
            Ok(())
        }
        fn exclude(&mut self, indices: &[usize]) -> Result<(), GeneralError> {
            self.removed.extend_from_slice(indices);
            Ok(())
        }
    }

    const fn root() -> RootBlocks<'static> {
        RootBlocks {
            advertiser_domains: Ok(None),
            app_bundles: Ok(None),
            categories: Ok(None),
            taxonomy: Ok(None),
        }
    }

    const fn receiver() -> ReceiverFacts<'static> {
        ReceiverFacts {
            original_index: 3,
            requested: "fake_wire_leaf",
            canonical: "fake_wire_base",
        }
    }

    fn candidate(index: usize) -> CandidateFacts<'static> {
        CandidateFacts {
            original_index: index,
            receiver: receiver(),
            impression_index: 5,
            media: MediaType::Banner,
            advertiser_domains: None,
            categories: None,
            taxonomy: None,
            attributes: None,
            deal_id: None,
        }
    }

    fn data(user_id: Option<&str>, precision: Option<Precision>) -> GeneralData<'_> {
        GeneralData {
            user_keywords: None,
            user_id,
            buyer_uid: None,
            device_advertising_id: None,
            user_coordinates: None,
            device_coordinates: None,
            device_ipv4: precision.map(|precision| Ipv4Fact {
                address: Ipv4Addr::new(192, 0, 2, 0),
                keep_bits: if precision == Precision::Exact {
                    32
                } else {
                    24
                },
                precision,
            }),
            device_ipv6: None,
            source_tid: None,
            impression_tids: &[],
        }
    }

    fn program_policy(settings: Value) -> ModulePolicy {
        let policy: ModulePolicy = serde_json::from_value(json!({
            "request_timing": {"minimum_bidder_window_ms": 17_u64, "construction_allowance_ms": 29_u64},
            "general": {"bidder_request": ["fake_general_writer"]},
            "general_settings": {"fake_general_writer": {"settings": settings}},
        })).unwrap();
        policy.validate().unwrap();
        policy
    }

    fn instance(policy: &ModulePolicy) -> Box<dyn GeneralModule + '_> {
        validate_config(policy).unwrap();
        let owner = auctioneer_provider::general::registrations()
            .iter()
            .find(|owner| owner.key == "fake_general_writer")
            .unwrap();
        (owner.factory)(policy.general_settings.as_ref())
    }

    #[test]
    fn generated_general_program_reaches_every_real_trait_stage() {
        let policy = program_policy(json!({
            "processed_action": "reject", "receiver_action": "reject",
            "raw_action": "keep", "raw_index": 7_i64,
            "aggregate_action": "exclude", "aggregate_index": 11_i64,
            "final_selected": 1_i64
        }));
        let module = instance(&policy);
        let mut actions = Proposals::default();
        assert_eq!(
            module.processed_auction_request(
                &ProcessedFacts {
                    root: root(),
                    impressions: &[],
                    requested_entries: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(AuctionDecision::RejectAuction)
        );
        assert_eq!(
            module.bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut actions
            ),
            Ok(ReceiverDecision::RejectReceiver)
        );
        let candidates = [candidate(7), candidate(11)];
        module
            .raw_bidder_response(
                &RawResponseFacts {
                    receiver: receiver(),
                    candidates: &candidates,
                    blocking_state: None,
                },
                &mut actions,
            )
            .unwrap();
        assert_eq!(actions.kept, [7]);
        module
            .all_processed_bid_responses(
                &AggregateFacts {
                    candidates: &candidates,
                    blocking_states: &[],
                },
                &mut actions,
            )
            .unwrap();
        assert_eq!(actions.removed, [11]);
        assert_eq!(
            module.auction_response(&FinalFacts {
                selected: &candidates
            }),
            Err(GeneralError::InvalidAction)
        );
        module
            .auction_response(&FinalFacts {
                selected: &candidates[..1],
            })
            .unwrap();
    }

    #[test]
    fn generated_general_predicates_observe_presence_and_supplied_precision() {
        let policy = program_policy(json!({
            "processed_action": "exclude", "processed_when": "present_user_id", "processed_index": 9_i64,
            "receiver_action": "reject", "receiver_when": "present_exact_ipv4"
        }));
        let module = instance(&policy);
        let entries = [RequestedEntryFacts {
            original_index: 9,
            receiver: receiver(),
            impression_index: 5,
        }];
        for (user, precision, removed, result) in [
            (None, None, false, ReceiverDecision::Continue),
            (Some("fake_id"), None, true, ReceiverDecision::Continue),
            (
                None,
                Some(Precision::Exact),
                false,
                ReceiverDecision::RejectReceiver,
            ),
            (
                Some("fake_id"),
                Some(Precision::Coarse),
                true,
                ReceiverDecision::Continue,
            ),
            (
                Some("fake_id"),
                Some(Precision::Exact),
                true,
                ReceiverDecision::RejectReceiver,
            ),
        ] {
            let values = data(user, precision);
            let mut actions = Proposals::default();
            assert_eq!(
                module.processed_auction_request(
                    &ProcessedFacts {
                        root: root(),
                        impressions: &[],
                        requested_entries: &entries,
                        data: Some(&values),
                    },
                    &mut actions
                ),
                Ok(AuctionDecision::Continue)
            );
            assert_eq!(
                actions.removed.as_slice(),
                if removed { &[9][..] } else { &[] }
            );
            assert_eq!(
                module.bidder_request(
                    &BidderFacts {
                        receiver: receiver(),
                        root: root(),
                        impressions: &[],
                        data: Some(&values),
                    },
                    &mut actions
                ),
                Ok(result)
            );
        }
    }

    #[test]
    fn generated_general_factory_uses_selected_request_owned_settings() {
        for name in [
            "fake_general_reader",
            "fake_general_writer",
            "fake_general_receiver_writer",
        ] {
            let retained = {
                let mut document = policy_document();
                document["general"] = json!({"bidder_request": [name]});
                document["general_settings"][name]["settings"] = json!({
                    "receiver_action": "block_receiver_name", "forbid_factory": false
                });
                let policy: ModulePolicy = serde_json::from_value(document).unwrap();
                policy.validate().unwrap();
                validate_config(&policy).unwrap();
                RuntimeModuleSettings::project(&policy)
            };
            let selected = to_value(retained.as_view().general.unwrap()).unwrap();
            assert_eq!(selected.as_object().unwrap().len(), 1);
            assert_eq!(
                selected[name]["settings"]["receiver_action"],
                json!("block_receiver_name")
            );
            let owner = auctioneer_provider::general::registrations()
                .iter()
                .find(|owner| owner.key == name)
                .unwrap();
            let module = (owner.factory)(retained.as_view().general);
            let mut actions = Proposals::default();
            assert_eq!(
                module.bidder_request(
                    &BidderFacts {
                        receiver: receiver(),
                        root: root(),
                        impressions: &[],
                        data: None,
                    },
                    &mut actions
                ),
                Ok(ReceiverDecision::Continue)
            );
            assert_eq!(actions.blocks, ["fake_wire_leaf"]);
        }
    }

    #[test]
    fn generated_general_invalid_settings_refuse_without_constructing_a_module() {
        for active in [false, true] {
            for (settings, field) in [
                (
                    json!({"processed_action": "untrusted-value"}),
                    "processed_action",
                ),
                (json!({"processed_action": "exclude"}), "processed_index"),
                (
                    json!({"receiver_action": "reject", "receiver_when": "untrusted-value"}),
                    "receiver_when",
                ),
                (
                    json!({"raw_action": "keep", "raw_index": -1_i64}),
                    "raw_index",
                ),
                (json!({"aggregate_index": 0_i64}), "aggregate_index"),
                (json!({"final_selected": -1_i64}), "final_selected"),
            ] {
                let mut settings = settings;
                settings["forbid_factory"] = json!(true);
                let mut policy = program_policy(settings);
                if !active {
                    policy.general.bidder_request.clear();
                }
                assert_eq!(
                    validate_config(&policy),
                    Err(ModuleConfigError {
                        field,
                        reason: "invalid_fake_program",
                    })
                );
            }
        }
    }

    #[test]
    fn generated_general_forbidden_constructor_requires_the_exact_sentinel() {
        let policy = program_policy(json!({"forbid_factory": true, "receiver_action": "reject"}));
        validate_config(&policy).unwrap();
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            let _module = instance(&policy);
        }));
        let payload = outcome
            .err()
            .expect("the real canonical constructor must refuse");
        assert_eq!(
            payload.downcast_ref::<&str>().copied(),
            Some("fake_general_forbidden_construction")
        );
        let positive =
            program_policy(json!({"forbid_factory": false, "receiver_action": "reject"}));
        assert_eq!(
            instance(&positive).bidder_request(
                &BidderFacts {
                    receiver: receiver(),
                    root: root(),
                    impressions: &[],
                    data: None,
                },
                &mut Proposals::default()
            ),
            Ok(ReceiverDecision::RejectReceiver)
        );
    }

    #[test]
    fn generated_general_instances_do_not_share_programs_or_call_history() {
        let reject = program_policy(json!({"receiver_action": "reject"}));
        let allow = program_policy(json!({"receiver_action": "continue"}));
        let reject = instance(&reject);
        let allow = instance(&allow);
        for _ in 0_u8..3 {
            for (module, expected) in [
                (&reject, ReceiverDecision::RejectReceiver),
                (&allow, ReceiverDecision::Continue),
            ] {
                assert_eq!(
                    module.bidder_request(
                        &BidderFacts {
                            receiver: receiver(),
                            root: root(),
                            impressions: &[],
                            data: None,
                        },
                        &mut Proposals::default()
                    ),
                    Ok(expected)
                );
            }
        }
    }
}
