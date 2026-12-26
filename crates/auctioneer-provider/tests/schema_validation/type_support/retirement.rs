//! Symbolic retirement rules from the existing resolved own-type graph.
//!
//! These rules retain child ownership. Runtime populations, last-release
//! schedules, numeric helper effects and target layout/stack facts are separate.
//! `Value`, `Number` and map profiles still require the existing dependency premise.
//! The report owner still owes dependency-tuple checks; this data discharges none.
//! Exact types remain in the paired `Graph`; `Closure` alone is not source proof.

use super::graph::{Body, Field, Graph, Id, Ty, Variant};
use crate::schema_validation::operations::premises::{
    CurrentPremiseObservation, DefaultRetirementStoragePremise,
};
use crate::schema_validation::work::{
    BorrowDuty, CallerCoverageInputs, CallerImpPreservation, CallerInspection, CallerKeyBytes,
    CallerPopulationLineage, CallerStorageSource, CapExpression, CheckedCallerSignature,
    SourceAnchor, SourceLifeRule, SourceRole,
};
use std::collections::{BTreeMap, BTreeSet};
use std::ptr::eq;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Rule {
    Scalar,
    String,
    RawString,
    // Opaque conditional dependency profiles, not interpreted dependency bodies.
    Value,
    Number,
    Own(Id),
    Option(Box<Self>),
    Vector(Box<Self>),
    SizedBox(Box<Self>),
    TreeMap { key: Box<Self>, value: Box<Self> },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum NominalRule {
    Struct(Vec<(String, Rule)>),
    ScalarEnum,
    // Only one alternative is active; never sum all alternatives as owners.
    FixedPayloadEnum(Vec<FixedPayloadVariant>),
    JsonField { payload: Rule },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct FixedPayloadVariant {
    name: String,
    fields: Vec<(String, Ty, Rule)>,
}

impl FixedPayloadVariant {
    pub(in crate::schema_validation) fn name(&self) -> &str {
        &self.name
    }

    pub(in crate::schema_validation) fn fields(&self) -> &[(String, Ty, Rule)] {
        &self.fields
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) struct Closure {
    // The paired graph retains exact field types and fixed-enum tags.
    roots: Vec<Id>,
    nodes: BTreeMap<Id, NominalRule>,
}

impl Closure {
    pub(super) fn roots(&self) -> &[Id] {
        &self.roots
    }

    pub(super) fn nodes(&self) -> &BTreeMap<Id, NominalRule> {
        &self.nodes
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum LastRelease {
    Unresolved,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum NormalRetirementRefusal {
    Correspondence,
}

/// Borrowed normal-cleanup type data from the existing source/rule pair.
/// This supplies no release-site join, population, cost or target fact.
#[derive(Debug)]
pub(in crate::schema_validation) struct NormalRetirement<'a> {
    graph: &'a Graph,
    closure: &'a Closure,
    last_release: LastRelease,
}

/// Owned graph/rule projection minted while the original source pair lives.
/// Reborrowing verifies correspondence; it is not a new reader or admission.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct OwnedNormalRetirement {
    graph: Graph,
    closure: Closure,
    last_release: LastRelease,
}

impl OwnedNormalRetirement {
    pub(in crate::schema_validation) fn paired(
        &self,
    ) -> Result<NormalRetirement<'_>, NormalRetirementRefusal> {
        if derive(&self.graph).as_ref() != Ok(&self.closure) {
            return Err(NormalRetirementRefusal::Correspondence);
        }
        let mut paired = NormalRetirement::new(&self.graph, &self.closure)?;
        paired.last_release = self.last_release;
        Ok(paired)
    }
}

impl<'a> NormalRetirement<'a> {
    pub(super) fn new(
        graph: &'a Graph,
        closure: &'a Closure,
    ) -> Result<Self, NormalRetirementRefusal> {
        if graph.roots.is_empty()
            || graph.roots != closure.roots
            || graph.roots.iter().any(|id| !graph.nodes.contains_key(id))
            || !graph.nodes.keys().eq(closure.nodes.keys())
        {
            return Err(NormalRetirementRefusal::Correspondence);
        }
        Ok(Self {
            graph,
            closure,
            last_release: LastRelease::Unresolved,
        })
    }

    pub(in crate::schema_validation) fn roots(&self) -> &[Id] {
        &self.graph.roots
    }

    pub(in crate::schema_validation) fn nodes(&self) -> &BTreeMap<Id, NominalRule> {
        self.closure.nodes()
    }

    pub(in crate::schema_validation) const fn last_release(&self) -> LastRelease {
        self.last_release
    }

    pub(in crate::schema_validation) fn owned_projection(
        &self,
    ) -> Result<OwnedNormalRetirement, NormalRetirementRefusal> {
        if derive(self.graph).as_ref() != Ok(self.closure) {
            return Err(NormalRetirementRefusal::Correspondence);
        }
        Ok(OwnedNormalRetirement {
            graph: self.graph.clone(),
            closure: self.closure.clone(),
            last_release: self.last_release,
        })
    }

    /// Logical requested-heap effect of the existing default release profiles.
    /// Counts/depth and allocator-body physical effects are separate owners.
    pub(in crate::schema_validation) fn default_release_storage(
        &self,
        numeric: &CurrentPremiseObservation,
    ) -> Result<DefaultReleaseStorage, ReleaseStorageRefusal> {
        let premise = numeric
            .default_retirement_storage_premise()
            .map_err(|_error| ReleaseStorageRefusal::Premise)?;
        let effects = release_storage_effects(self.graph, self.closure)?;
        Ok(DefaultReleaseStorage {
            graph: self.graph.clone(),
            rules: self.closure.clone(),
            premise,
            effects,
        })
    }

    pub(in crate::schema_validation) fn bind_caller_storage(
        &self,
        caller: &'a CallerInspection,
    ) -> Result<CallerStorageClosure<'a>, SchemaFieldBindingRefusal> {
        let source = caller
            .storage_source()
            .map_err(|_error| SchemaFieldBindingRefusal::SourceOwnership)?;
        let fields = self.bind_schema_fields(caller)?;
        // The source is produced only by the exact uninterrupted recipe.
        // Bind the original owner-return signature too, rather than treating
        // the enclosing vector as inferred from a loop label.
        let materialize =
            schema_signature(caller, SourceRole::ExchangeSplit, "materialize_per_bidder")?;
        if self.signature_root(materialize, "PerBidderRequest")?.id != fields.scoped.id {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        let requested_bytes_upper = reporting_requested_bytes_upper(source, &fields)?;
        let protocols = bind_source_life_rules(source, &fields);
        Ok(CallerStorageClosure {
            retirement: NormalRetirement {
                graph: self.graph,
                closure: self.closure,
                last_release: self.last_release,
            },
            fields,
            source,
            protocols,
            requested_bytes_upper,
            requirements: vec![
                CallerStorageRequirement::CompilerStdBackendAbiChecksPanicAndFeatures,
                CallerStorageRequirement::BorrowedAndScopedRequestStorageCharge,
                CallerStorageRequirement::RequestedKeyBytesAndImpressionCapBinding,
                CallerStorageRequirement::CoordinatorAndScalarOperandStorage,
                CallerStorageRequirement::GeneratedTemporarySerialRelease,
            ],
        })
    }

    fn bind_schema_fields(
        &self,
        caller: &CallerInspection,
    ) -> Result<SchemaFieldBindings<'a>, SchemaFieldBindingRefusal> {
        let retain = schema_signature(caller, SourceRole::ExchangeSchema, "retain_valid")?;
        let admission = schema_signature(caller, SourceRole::ExchangeSchema, "admit")?;
        let error = schema_signature(caller, SourceRole::ExchangeSchema, "error")?;
        mutable_nominal_parameter(retain.signature(), "request", "BidRequest")?;
        mutable_nominal_parameter(admission.signature(), "pbr", "PerBidderRequest")?;
        let syn::ReturnType::Type(_, return_type) = &error.signature().output else {
            return Err(SchemaFieldBindingRefusal::SignatureShape);
        };
        if !matches!(return_type.as_ref(), syn::Type::Path(path)
            if path.qself.is_none() && path.path.is_ident("ErrorEntry"))
        {
            return Err(SchemaFieldBindingRefusal::SignatureShape);
        }
        let request = self.signature_root(retain, "BidRequest")?;
        let report = self.signature_root(error, "ErrorEntry")?;
        let scoped = self.signature_root(admission, "PerBidderRequest")?;
        if self.signature_root(retain, "ErrorEntry")?.id != report.id {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        let (impression, impression_vector) = self.bind_impression_vector(request.id)?;
        let request_field = self.bind_own_field(scoped.id, "request", request.id)?;
        let message_field = self.bind_message_field(report.id)?;
        let key = self.bind_bidder_key(scoped.id)?;
        Ok(SchemaFieldBindings {
            request,
            impression,
            report,
            scoped,
            key,
            impression_vector,
            request_field,
            message_field,
        })
    }

    fn signature_root(
        &self,
        signature: &CheckedCallerSignature,
        local: &str,
    ) -> Result<BoundRetirementOwner<'a>, SchemaFieldBindingRefusal> {
        self.imported_root(
            signature
                .canonical_import(local)
                .map_err(|_error| SchemaFieldBindingRefusal::CanonicalImport)?,
        )
    }

    fn imported_root(
        &self,
        canonical: &str,
    ) -> Result<BoundRetirementOwner<'a>, SchemaFieldBindingRefusal> {
        let (module, name) = canonical
            .rsplit_once("::")
            .ok_or(SchemaFieldBindingRefusal::CanonicalImport)?;
        let mut matching = self
            .graph
            .roots
            .iter()
            .filter(|id| id.module == module && id.name == name && id.arguments.is_empty());
        let id = matching
            .next()
            .ok_or(SchemaFieldBindingRefusal::MissingRoot)?;
        if matching.next().is_some() {
            return Err(SchemaFieldBindingRefusal::AmbiguousRoot);
        }
        self.bound_owner(id)
    }

    fn bound_owner(
        &self,
        id: &'a Id,
    ) -> Result<BoundRetirementOwner<'a>, SchemaFieldBindingRefusal> {
        if !self.graph.nodes.contains_key(id) {
            return Err(SchemaFieldBindingRefusal::MissingNode);
        }
        let rule = self
            .closure
            .nodes
            .get(id)
            .ok_or(SchemaFieldBindingRefusal::MissingNode)?;
        Ok(BoundRetirementOwner { id, rule })
    }

    fn bind_impression_vector(
        &self,
        request: &Id,
    ) -> Result<(BoundRetirementOwner<'a>, &'a Rule), SchemaFieldBindingRefusal> {
        let (ty, rule) = self.paired_field(request, "imp")?;
        let (Ty::External("std::vec::Vec", arguments), Rule::Vector(element_rule)) = (ty, rule)
        else {
            return Err(SchemaFieldBindingRefusal::FieldShape);
        };
        let [Ty::Own(element_id)] = arguments.as_slice() else {
            return Err(SchemaFieldBindingRefusal::FieldShape);
        };
        if !matches!(element_rule.as_ref(), Rule::Own(rule_id) if rule_id == element_id) {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        let impression = self.imported_root("auctioneer_openrtb::types::bid_request::Imp")?;
        if impression.id != element_id {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        Ok((impression, rule))
    }

    fn bind_message_field(&self, report: &Id) -> Result<&'a Rule, SchemaFieldBindingRefusal> {
        let (ty, rule) = self.paired_field(report, "message")?;
        if !matches!((ty, rule),
            (Ty::External("std::string::String", arguments), Rule::String) if arguments.is_empty())
        {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        Ok(rule)
    }

    fn bind_own_field(
        &self,
        owner: &Id,
        field: &str,
        expected: &Id,
    ) -> Result<&'a Rule, SchemaFieldBindingRefusal> {
        let (ty, rule) = self.paired_field(owner, field)?;
        if !matches!((ty, rule), (Ty::Own(source_id), Rule::Own(rule_id))
            if source_id == expected && rule_id == expected)
        {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        Ok(rule)
    }

    fn bind_bidder_key(
        &self,
        scoped: &Id,
    ) -> Result<BoundRetirementOwner<'a>, SchemaFieldBindingRefusal> {
        let (ty, rule) = self.paired_field(scoped, "bidder")?;
        let (Ty::Own(id), Rule::Own(rule_id)) = (ty, rule) else {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        };
        if id != rule_id
            || id.module != "auctioneer_provider::types"
            || id.name != "BidderName"
            || !id.arguments.is_empty()
        {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        let (payload, payload_rule) = self.paired_field(id, "0")?;
        if !matches!((payload, payload_rule),
            (Ty::External("std::boxed::Box", arguments), Rule::RawString)
            if matches!(arguments.as_slice(),
                [Ty::External("core::primitive::str", nested)] if nested.is_empty()))
        {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        self.bound_owner(id)
    }

    fn paired_field(
        &self,
        owner: &Id,
        name: &str,
    ) -> Result<(&'a Ty, &'a Rule), SchemaFieldBindingRefusal> {
        let Some(Body::Struct(fields)) = self.graph.nodes.get(owner) else {
            return Err(SchemaFieldBindingRefusal::FieldShape);
        };
        let Some(NominalRule::Struct(rules)) = self.closure.nodes.get(owner) else {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        };
        let mut source_fields = fields.iter().filter(|field| field.name == name);
        let field = source_fields
            .next()
            .ok_or(SchemaFieldBindingRefusal::FieldShape)?;
        if source_fields.next().is_some() {
            return Err(SchemaFieldBindingRefusal::FieldShape);
        }
        let mut field_rules = rules.iter().filter(|(field_name, _)| field_name == name);
        let (_, rule) = field_rules
            .next()
            .ok_or(SchemaFieldBindingRefusal::SourceRuleMismatch)?;
        if field_rules.next().is_some() {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        Ok((&field.ty, rule))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SchemaFieldBindingRefusal {
    CallerContract,
    MissingSignature,
    AmbiguousSignature,
    SignatureShape,
    CanonicalImport,
    MissingRoot,
    AmbiguousRoot,
    MissingNode,
    FieldShape,
    SourceRuleMismatch,
    SourceOwnership,
    PopulationCorrespondence,
    NumericPremise,
}

#[derive(Clone, Copy, Debug)]
pub(in crate::schema_validation) struct BoundRetirementOwner<'a> {
    id: &'a Id,
    rule: &'a NominalRule,
}

impl BoundRetirementOwner<'_> {
    pub(in crate::schema_validation) fn id(&self) -> &Id {
        self.id
    }
    pub(in crate::schema_validation) fn rule(&self) -> &NominalRule {
        self.rule
    }
}

#[derive(Debug)]
pub(in crate::schema_validation) struct SchemaFieldBindings<'a> {
    request: BoundRetirementOwner<'a>,
    impression: BoundRetirementOwner<'a>,
    report: BoundRetirementOwner<'a>,
    scoped: BoundRetirementOwner<'a>,
    key: BoundRetirementOwner<'a>,
    impression_vector: &'a Rule,
    request_field: &'a Rule,
    message_field: &'a Rule,
}

impl SchemaFieldBindings<'_> {
    pub(in crate::schema_validation) fn request(&self) -> BoundRetirementOwner<'_> {
        self.request
    }
    pub(in crate::schema_validation) fn impression(&self) -> BoundRetirementOwner<'_> {
        self.impression
    }
    pub(in crate::schema_validation) fn report(&self) -> BoundRetirementOwner<'_> {
        self.report
    }
    pub(in crate::schema_validation) fn scoped(&self) -> BoundRetirementOwner<'_> {
        self.scoped
    }
    pub(in crate::schema_validation) fn key(&self) -> BoundRetirementOwner<'_> {
        self.key
    }
    pub(in crate::schema_validation) fn impression_vector(&self) -> &Rule {
        self.impression_vector
    }
    pub(in crate::schema_validation) fn request_field(&self) -> &Rule {
        self.request_field
    }
    pub(in crate::schema_validation) fn message_field(&self) -> &Rule {
        self.message_field
    }
}

/// Conditional common formula operands, not installed target sizes.
/// `ReportingNode` is the approved Leaf/Internal `private_struct_slot_bound`
/// recipe: parent, `MaybeUninit<u16>`, `u16`, eleven K/V slots; then twelve
/// edge slots. K and `Vec<ErrorEntry>` V retain their actual bound identities.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStorageBound {
    Literal(u64),
    PreparedRootKeyBytes(CallerKeyBytes),
    CallerCap(CapExpression),
    Inline(Id),
    ReportingNode { key: Id, entry: Id },
    Add(Vec<Self>),
    Multiply(Vec<Self>),
    Maximum(Vec<Self>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SchemaLifeEffect {
    VacantEntryAndEagerKey,
    PushTransfersOrRetiresItsInitializedArgumentOnUnwind,
    RetainDriverRetiresRejectedImpAndGuardPreservesSuffix,
    BorrowReturnDoesNotRetireRequest,
    EnclosingScopedVectorOwnsSchemaUnwind,
    ExpiryEnvironmentBorrowsCallerOwners,
    MixedReportingTransferNotRetirement,
}

#[derive(Debug)]
pub(in crate::schema_validation) struct BoundSourceLifeRule<'a> {
    source: &'a SourceLifeRule,
    owners: Vec<BoundRetirementOwner<'a>>,
    effect: SchemaLifeEffect,
}

impl BoundSourceLifeRule<'_> {
    pub(in crate::schema_validation) fn source(&self) -> &SourceLifeRule {
        self.source
    }
    pub(in crate::schema_validation) fn owners(&self) -> &[BoundRetirementOwner<'_>] {
        &self.owners
    }
    pub(in crate::schema_validation) fn effect(&self) -> SchemaLifeEffect {
        self.effect
    }
}

/// These are composition inputs still owed by their existing report owners,
/// not passed flags or assumptions fabricated by the source/type projection.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum CallerStorageRequirement {
    CompilerStdBackendAbiChecksPanicAndFeatures,
    BorrowedAndScopedRequestStorageCharge,
    RequestedKeyBytesAndImpressionCapBinding,
    CoordinatorAndScalarOperandStorage,
    GeneratedTemporarySerialRelease,
}

/// Concrete parent-composition operands, not target layout or memory fit.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerBorrowedStorageOperands {
    prepared: Id,
    request: Id,
    scoped: Id,
    impression: Id,
    prepared_request_field: Rule,
    scoped_request_field: Rule,
    impression_vector: Rule,
    nodes_upper: CapExpression,
    key_bytes: CallerKeyBytes,
    source_limits: Vec<SourceAnchor>,
    borrow: BorrowDuty,
}

impl CallerBorrowedStorageOperands {
    pub(in crate::schema_validation) fn owners(&self) -> [&Id; 4] {
        [
            &self.prepared,
            &self.request,
            &self.scoped,
            &self.impression,
        ]
    }
    pub(in crate::schema_validation) fn owner_fields(&self) -> [&Rule; 3] {
        [
            &self.prepared_request_field,
            &self.scoped_request_field,
            &self.impression_vector,
        ]
    }
    pub(in crate::schema_validation) fn nodes_upper(&self) -> &CapExpression {
        &self.nodes_upper
    }
    pub(in crate::schema_validation) fn key_bytes(&self) -> &CallerKeyBytes {
        &self.key_bytes
    }
    pub(in crate::schema_validation) fn source_limits(&self) -> &[SourceAnchor] {
        &self.source_limits
    }
    pub(in crate::schema_validation) fn borrow(&self) -> BorrowDuty {
        self.borrow
    }
}

/// Successful caller coverage supplies actual owned operands to the report.
/// Coordinator/scalar/catalogue receipts and generated serial-release receipts
/// must still be composed there; success is not a whole-Storage marker.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct CallerCoverageOperands {
    imp_preservation: CallerImpPreservation,
    populations: CallerPopulationLineage,
    reporting_requested_bytes: CallerStorageBound,
    borrowed_storage: CallerBorrowedStorageOperands,
}

impl CallerCoverageOperands {
    pub(in crate::schema_validation) fn imp_preservation(&self) -> &CallerImpPreservation {
        &self.imp_preservation
    }
    pub(in crate::schema_validation) fn populations(&self) -> &CallerPopulationLineage {
        &self.populations
    }
    pub(in crate::schema_validation) fn reporting_requested_bytes(&self) -> &CallerStorageBound {
        &self.reporting_requested_bytes
    }
    pub(in crate::schema_validation) fn borrowed_storage(&self) -> &CallerBorrowedStorageOperands {
        &self.borrowed_storage
    }
}

/// A source/type ownership join with a schema-created requested-byte envelope.
/// Its presence is not `CommonSourceComplete`: every requirement below still
/// needs its actual producer/covered-by join. No normalized `Closure` is used
/// without the paired original `Graph`.
#[derive(Debug)]
pub(in crate::schema_validation) struct CallerStorageClosure<'a> {
    retirement: NormalRetirement<'a>,
    fields: SchemaFieldBindings<'a>,
    source: &'a CallerStorageSource,
    protocols: Vec<BoundSourceLifeRule<'a>>,
    requested_bytes_upper: CallerStorageBound,
    requirements: Vec<CallerStorageRequirement>,
}

impl CallerStorageClosure<'_> {
    pub(in crate::schema_validation) fn retirement(&self) -> &NormalRetirement<'_> {
        &self.retirement
    }
    pub(in crate::schema_validation) fn fields(&self) -> &SchemaFieldBindings<'_> {
        &self.fields
    }
    pub(in crate::schema_validation) fn source(&self) -> &CallerStorageSource {
        self.source
    }
    pub(in crate::schema_validation) fn protocols(&self) -> &[BoundSourceLifeRule<'_>] {
        &self.protocols
    }
    pub(in crate::schema_validation) fn requested_bytes_upper(&self) -> &CallerStorageBound {
        &self.requested_bytes_upper
    }
    pub(in crate::schema_validation) fn requirements(&self) -> &[CallerStorageRequirement] {
        &self.requirements
    }
    pub(in crate::schema_validation) fn common_coverage(
        &self,
        inputs: &CallerCoverageInputs<'_>,
        numeric: &CurrentPremiseObservation,
    ) -> Result<CallerCoverageOperands, SchemaFieldBindingRefusal> {
        // Validate the existing bound observation even at zero. This is no
        // source occurrence/population assertion or additional numeric row.
        numeric
            .coordinator_base_effects(0, 0)
            .map_err(|_error| SchemaFieldBindingRefusal::NumericPremise)?;
        self.source_coverage(inputs)
    }

    fn source_coverage(
        &self,
        inputs: &CallerCoverageInputs<'_>,
    ) -> Result<CallerCoverageOperands, SchemaFieldBindingRefusal> {
        if !eq(inputs.storage(), self.source)
            || inputs.lineage().impressions() != self.source.impressions()
            || inputs.lineage().bidders() != self.source.bidders()
            || inputs.lineage().scoped_nodes() != self.source.scoped_nodes()
            || inputs.imp_preservation().impressions_upper() != self.source.impressions()
            || inputs.imp_preservation().imp_nodes_upper() != self.source.scoped_nodes()
        {
            return Err(SchemaFieldBindingRefusal::PopulationCorrespondence);
        }
        let fields = self.retirement.bind_schema_fields(inputs.caller())?;
        if fields.request.id != self.fields.request.id
            || fields.scoped.id != self.fields.scoped.id
            || fields.impression.id != self.fields.impression.id
            || fields.report.id != self.fields.report.id
            || fields.key.id != self.fields.key.id
        {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        let entry = schema_signature(inputs.caller(), SourceRole::ExchangeRun, "run_auction")?;
        let prepared = self
            .retirement
            .signature_root(entry, "NormalizedBidRequest")?;
        let prepared_field =
            self.retirement
                .bind_own_field(prepared.id, "inner", fields.request.id)?;
        let reporting_requested_bytes = reporting_requested_bytes_upper(inputs.storage(), &fields)?;
        if reporting_requested_bytes != self.requested_bytes_upper {
            return Err(SchemaFieldBindingRefusal::SourceRuleMismatch);
        }
        Ok(CallerCoverageOperands {
            imp_preservation: inputs.imp_preservation().clone(),
            populations: inputs.lineage().clone(),
            reporting_requested_bytes,
            borrowed_storage: CallerBorrowedStorageOperands {
                prepared: prepared.id.clone(),
                request: fields.request.id.clone(),
                scoped: fields.scoped.id.clone(),
                impression: fields.impression.id.clone(),
                prepared_request_field: prepared_field.clone(),
                scoped_request_field: fields.request_field.clone(),
                impression_vector: fields.impression_vector.clone(),
                nodes_upper: inputs.lineage().scoped_nodes().clone(),
                key_bytes: inputs.storage().key_bytes().clone(),
                source_limits: inputs.storage().request_limits().to_vec(),
                borrow: inputs.lineage().borrow(),
            },
        })
    }
}

fn bind_source_life_rules<'a>(
    source: &'a CallerStorageSource,
    fields: &SchemaFieldBindings<'a>,
) -> Vec<BoundSourceLifeRule<'a>> {
    source
        .rules()
        .iter()
        .map(|rule| {
            let (owners, effect) = match rule {
                SourceLifeRule::VacantReportingEntry { .. } => (
                    vec![fields.key, fields.report],
                    SchemaLifeEffect::VacantEntryAndEagerKey,
                ),
                SourceLifeRule::ErrorTransfer { .. } => (
                    vec![fields.report],
                    SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind,
                ),
                SourceLifeRule::RetainDriver { .. } => (
                    vec![fields.request, fields.impression],
                    SchemaLifeEffect::RetainDriverRetiresRejectedImpAndGuardPreservesSuffix,
                ),
                SourceLifeRule::RequestBorrow { .. } => (
                    vec![fields.scoped, fields.request],
                    SchemaLifeEffect::BorrowReturnDoesNotRetireRequest,
                ),
                SourceLifeRule::ScopedRequestOwner { .. } => (
                    vec![fields.scoped, fields.request, fields.impression],
                    SchemaLifeEffect::EnclosingScopedVectorOwnsSchemaUnwind,
                ),
                SourceLifeRule::ReportingHandoff { .. } => (
                    vec![fields.key, fields.report],
                    SchemaLifeEffect::MixedReportingTransferNotRetirement,
                ),
                SourceLifeRule::NativeExpiryBorrow { .. } => (
                    Vec::new(),
                    SchemaLifeEffect::ExpiryEnvironmentBorrowsCallerOwners,
                ),
            };
            BoundSourceLifeRule {
                source: rule,
                owners,
                effect,
            }
        })
        .collect()
}

fn reporting_requested_bytes_upper(
    source: &CallerStorageSource,
    fields: &SchemaFieldBindings<'_>,
) -> Result<CallerStorageBound, SchemaFieldBindingRefusal> {
    use CallerStorageBound::{
        Add, CallerCap, Inline, Literal, Maximum, Multiply, PreparedRootKeyBytes, ReportingNode,
    };
    let max_message = source
        .fixed_messages()
        .iter()
        .map(|(_, bytes)| *bytes)
        .max()
        .ok_or(SchemaFieldBindingRefusal::SourceOwnership)?;
    // Either one funding error, or at most one error per reached impression.
    let pushes = Maximum(vec![Literal(1), CallerCap(source.impressions().clone())]);
    // The fresh vacant Entry proves l0=c0=0. This is the approved whole
    // geometric capacity history, not an assumption of two allocations total.
    let capacity = Maximum(vec![Literal(8), Multiply(vec![Literal(2), pushes.clone()])]);
    let vector = Multiply(vec![Literal(2), capacity, Inline(fields.report.id.clone())]);
    let per_bidder = Add(vec![
        PreparedRootKeyBytes(source.key_bytes().clone()),
        Multiply(vec![
            Literal(66),
            ReportingNode {
                key: fields.key.id.clone(),
                entry: fields.report.id.clone(),
            },
        ]),
        Multiply(vec![pushes, Literal(max_message)]),
        vector,
    ]);
    // Cumulative schema-created requests conservatively bound their live
    // overlap; existing request/mixed-list storage is not set to zero here.
    Ok(Multiply(vec![
        CallerCap(source.bidders().clone()),
        per_bidder,
    ]))
}

// Original retained signatures and canonical import chains, never a local
// nominal spelling alone, select an existing Graph root.
fn schema_signature<'a>(
    caller: &'a CallerInspection,
    role: SourceRole,
    item: &str,
) -> Result<&'a CheckedCallerSignature, SchemaFieldBindingRefusal> {
    let signatures = caller
        .checked_signatures()
        .map_err(|_error| SchemaFieldBindingRefusal::CallerContract)?;
    let mut matching = signatures
        .iter()
        .filter(|signature| signature.source().context_source() == Some((role, item)));
    let signature = matching
        .next()
        .ok_or(SchemaFieldBindingRefusal::MissingSignature)?;
    if matching.next().is_some() {
        return Err(SchemaFieldBindingRefusal::AmbiguousSignature);
    }
    Ok(signature)
}

fn mutable_nominal_parameter(
    signature: &syn::Signature,
    parameter: &str,
    nominal: &str,
) -> Result<(), SchemaFieldBindingRefusal> {
    let mut matching = signature.inputs.iter().filter_map(|input| {
        let syn::FnArg::Typed(typed_parameter) = input else {
            return None;
        };
        matches!(typed_parameter.pat.as_ref(), syn::Pat::Ident(name) if name.ident == parameter)
            .then_some(typed_parameter)
    });
    let typed_parameter = matching
        .next()
        .ok_or(SchemaFieldBindingRefusal::SignatureShape)?;
    if matching.next().is_some() {
        return Err(SchemaFieldBindingRefusal::SignatureShape);
    }
    let syn::Type::Reference(reference) = typed_parameter.ty.as_ref() else {
        return Err(SchemaFieldBindingRefusal::SignatureShape);
    };
    if reference.mutability.is_none()
        || !matches!(reference.elem.as_ref(), syn::Type::Path(path)
            if path.qself.is_none() && path.path.is_ident(nominal))
    {
        return Err(SchemaFieldBindingRefusal::SignatureShape);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum RequestedHeapReleaseEffect {
    // No numeric zero inferred from work. The conditional standard profile
    // releases existing backing owners and recursively releases children.
    ReleaseExistingOnly,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum ReleaseStorageRefusal {
    Premise,
    SourceRulePair,
    MissingOwner,
}

/// Owned diagnostic projection made while the original source pair is held.
/// Both source topology and rules remain paired; rules alone grant nothing.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct DefaultReleaseStorage {
    graph: Graph,
    rules: Closure,
    premise: DefaultRetirementStoragePremise,
    effects: BTreeSet<Id>,
}

impl DefaultReleaseStorage {
    pub(in crate::schema_validation) fn roots(&self) -> &[Id] {
        &self.graph.roots
    }
    pub(in crate::schema_validation) fn premise(&self) -> &DefaultRetirementStoragePremise {
        &self.premise
    }
    pub(in crate::schema_validation) fn effect(
        &self,
        owner: &Id,
    ) -> Result<RequestedHeapReleaseEffect, ReleaseStorageRefusal> {
        // Read both halves even in the retained owned projection.
        if !self.graph.nodes.contains_key(owner) || !self.rules.nodes.contains_key(owner) {
            return Err(ReleaseStorageRefusal::MissingOwner);
        }
        release_storage_effect(&self.effects, owner)
    }
}

fn release_storage_effects(
    graph: &Graph,
    closure: &Closure,
) -> Result<BTreeSet<Id>, ReleaseStorageRefusal> {
    if derive(graph).as_ref() != Ok(closure)
        || graph.roots != closure.roots
        || !graph.nodes.keys().eq(closure.nodes.keys())
    {
        return Err(ReleaseStorageRefusal::SourceRulePair);
    }
    let mut effects = BTreeSet::new();
    for (owner, rule) in &closure.nodes {
        release_nominal_storage(rule, closure)?;
        effects.insert(owner.clone());
    }
    Ok(effects)
}

fn release_storage_effect(
    effects: &BTreeSet<Id>,
    owner: &Id,
) -> Result<RequestedHeapReleaseEffect, ReleaseStorageRefusal> {
    if effects.contains(owner) {
        Ok(RequestedHeapReleaseEffect::ReleaseExistingOnly)
    } else {
        Err(ReleaseStorageRefusal::MissingOwner)
    }
}

fn release_nominal_storage(
    nominal: &NominalRule,
    closure: &Closure,
) -> Result<(), ReleaseStorageRefusal> {
    match nominal {
        NominalRule::Struct(fields) => {
            for (_, field) in fields {
                release_rule_storage(field, closure)?;
            }
        }
        NominalRule::ScalarEnum => {}
        NominalRule::FixedPayloadEnum(variants) => {
            // Classification covers each possible active variant; it never
            // sums variants or invents a population of initialized children.
            for variant in variants {
                for (_, _, field) in &variant.fields {
                    release_rule_storage(field, closure)?;
                }
            }
        }
        NominalRule::JsonField { payload } => release_rule_storage(payload, closure)?,
    }
    Ok(())
}

fn release_rule_storage(rule: &Rule, closure: &Closure) -> Result<(), ReleaseStorageRefusal> {
    match rule {
        // String/raw string free their existing backing owner. Value/Number
        // are only the existing ordinary dependency profiles, never a new
        // interpreter or a custom/shared ownership generalization.
        Rule::Scalar | Rule::String | Rule::RawString | Rule::Value | Rule::Number => Ok(()),
        Rule::Own(owner) => {
            // The paired derivation above proves acyclicity, and the outer
            // pass checks every reachable nominal. Do not expand each shared
            // declaration path repeatedly or inspect runtime populations.
            closure
                .nodes
                .get(owner)
                .map(|_| ())
                .ok_or(ReleaseStorageRefusal::MissingOwner)
        }
        Rule::Option(child) | Rule::Vector(child) | Rule::SizedBox(child) => {
            // Default drop, retain release and unwind guards move/release
            // existing owners; no reserve/clone/construction row is applied.
            release_rule_storage(child, closure)
        }
        Rule::TreeMap { key, value } => {
            // The approved consuming/deallocating traversal holds its guard
            // and navigation state inline; child effects remain recursive.
            release_rule_storage(key, closure)?;
            release_rule_storage(value, closure)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    MissingOwner,
    UnsupportedType,
    RecursiveOwner,
}

pub(super) fn derive(graph: &Graph) -> Result<Closure, Refusal> {
    if graph.roots.is_empty()
        || graph.roots.iter().collect::<BTreeSet<_>>().len() != graph.roots.len()
        || graph
            .roots
            .iter()
            .any(|root| !graph.nodes.contains_key(root))
    {
        return Err(Refusal::MissingOwner);
    }
    let mut nodes = BTreeMap::new();
    let mut visiting = BTreeSet::new();
    for root in &graph.roots {
        derive_owner(root, graph, &mut nodes, &mut visiting)?;
    }
    Ok(Closure {
        roots: graph.roots.clone(),
        nodes,
    })
}

fn derive_owner(
    id: &Id,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<(), Refusal> {
    if nodes.contains_key(id) {
        return Ok(());
    }
    if !visiting.insert(id.clone()) {
        return Err(Refusal::RecursiveOwner);
    }
    let body = graph.nodes.get(id).ok_or(Refusal::MissingOwner)?;
    let rule = if id.module == "auctioneer_openrtb::types::field" && id.name == "JsonField" {
        derive_json_field(id, body, graph, nodes, visiting)?
    } else if id.module == "auctioneer_openrtb::ext::request_prebid" && id.name == "DebugSignal" {
        derive_debug_signal(id, body, graph, nodes, visiting)?
    } else {
        if !id.arguments.is_empty() {
            return Err(Refusal::UnsupportedType);
        }
        match body {
            Body::Struct(fields) => {
                let mut names = BTreeSet::new();
                let mut rules = Vec::new();
                for field in fields {
                    if !names.insert(field.name.as_str()) {
                        return Err(Refusal::UnsupportedType);
                    }
                    rules.push((
                        field.name.clone(),
                        derive_type(&field.ty, graph, nodes, visiting)?,
                    ));
                }
                NominalRule::Struct(rules)
            }
            Body::Enum(variants) => {
                let mut names = BTreeSet::new();
                if variants.is_empty()
                    || variants.iter().any(|variant| {
                        !variant.fields.is_empty() || !names.insert(variant.name.as_str())
                    })
                {
                    return Err(Refusal::UnsupportedType);
                }
                NominalRule::ScalarEnum
            }
        }
    };
    visiting.remove(id);
    nodes.insert(id.clone(), rule);
    Ok(())
}

// Only this existing canonical own type has the finite scalar-payload profile.
// The paired graph and existing compiled no-Drop witness still own provenance.
fn derive_debug_signal(
    id: &Id,
    body: &Body,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<NominalRule, Refusal> {
    if !id.arguments.is_empty() {
        return Err(Refusal::UnsupportedType);
    }
    let Body::Enum(variants) = body else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Variant {
            name: int,
            fields: int_fields,
        },
        Variant {
            name: boolean,
            fields: bool_fields,
        },
    ] = variants.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Field {
            name: int_field,
            ty: Ty::External("core::primitive::i32", int_arguments),
        },
    ] = int_fields.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    let [
        Field {
            name: bool_field,
            ty: Ty::External("core::primitive::bool", bool_arguments),
        },
    ] = bool_fields.as_slice()
    else {
        return Err(Refusal::UnsupportedType);
    };
    if int != "Int"
        || boolean != "Bool"
        || int_field != "0"
        || bool_field != "0"
        || !int_arguments.is_empty()
        || !bool_arguments.is_empty()
    {
        return Err(Refusal::UnsupportedType);
    }
    let alternatives = variants
        .iter()
        .map(|variant| {
            let fields = variant
                .fields
                .iter()
                .map(|field| {
                    Ok((
                        field.name.clone(),
                        field.ty.clone(),
                        derive_type(&field.ty, graph, nodes, visiting)?,
                    ))
                })
                .collect::<Result<Vec<_>, Refusal>>()?;
            Ok(FixedPayloadVariant {
                name: variant.name.clone(),
                fields,
            })
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    Ok(NominalRule::FixedPayloadEnum(alternatives))
}

fn derive_json_field(
    id: &Id,
    body: &Body,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<NominalRule, Refusal> {
    let [payload] = id.arguments.as_slice() else {
        return Err(Refusal::UnsupportedType);
    };
    let Body::Enum(variants) = body else {
        return Err(Refusal::UnsupportedType);
    };
    if !matches!(
        variants.as_slice(),
        [
            Variant { name: missing, fields: missing_fields },
            Variant { name: null, fields: null_fields },
            Variant { name: value, fields: value_fields },
        ] if missing == "Missing"
            && missing_fields.is_empty()
            && null == "Null"
            && null_fields.is_empty()
            && value == "Value"
            && matches!(value_fields.as_slice(), [field]
                if field.name == "0" && field.ty == *payload)
    ) {
        return Err(Refusal::UnsupportedType);
    }
    Ok(NominalRule::JsonField {
        payload: derive_type(payload, graph, nodes, visiting)?,
    })
}

fn derive_type(
    ty: &Ty,
    graph: &Graph,
    nodes: &mut BTreeMap<Id, NominalRule>,
    visiting: &mut BTreeSet<Id>,
) -> Result<Rule, Refusal> {
    match ty {
        Ty::Own(id) => {
            derive_owner(id, graph, nodes, visiting)?;
            Ok(Rule::Own(id.clone()))
        }
        Ty::Parameter(_) => Err(Refusal::UnsupportedType),
        Ty::External(name, arguments) => match (*name, arguments.as_slice()) {
            (
                "()"
                | "core::primitive::bool"
                | "core::primitive::char"
                | "core::primitive::u8"
                | "core::primitive::u16"
                | "core::primitive::u32"
                | "core::primitive::u64"
                | "core::primitive::u128"
                | "core::primitive::usize"
                | "core::primitive::i8"
                | "core::primitive::i16"
                | "core::primitive::i32"
                | "core::primitive::i64"
                | "core::primitive::i128"
                | "core::primitive::isize"
                | "core::primitive::f32"
                | "core::primitive::f64",
                [],
            ) => Ok(Rule::Scalar),
            ("std::string::String", []) => Ok(Rule::String),
            ("serde_json::Value", []) => Ok(Rule::Value),
            ("serde_json::Number", []) => Ok(Rule::Number),
            ("core::option::Option", [payload]) => Ok(Rule::Option(Box::new(derive_type(
                payload, graph, nodes, visiting,
            )?))),
            ("std::vec::Vec", [element]) => Ok(Rule::Vector(Box::new(derive_type(
                element, graph, nodes, visiting,
            )?))),
            (
                "std::boxed::Box",
                [
                    Ty::External(
                        "core::primitive::str" | "serde_json::value::RawValue",
                        pointee_arguments,
                    ),
                ],
            ) if pointee_arguments.is_empty() => Ok(Rule::RawString),
            // Every other accepted rule describes a known sized owner. Bare str,
            // RawValue, unknown types and custom-allocator arities never reach it.
            ("std::boxed::Box", [pointee]) => Ok(Rule::SizedBox(Box::new(derive_type(
                pointee, graph, nodes, visiting,
            )?))),
            ("std::collections::BTreeMap", [key, value]) => Ok(Rule::TreeMap {
                key: Box::new(derive_type(key, graph, nodes, visiting)?),
                value: Box::new(derive_type(value, graph, nodes, visiting)?),
            }),
            (
                "serde_json::Map",
                [
                    Ty::External("std::string::String", key_arguments),
                    Ty::External("serde_json::Value", value_arguments),
                ],
            ) if key_arguments.is_empty() && value_arguments.is_empty() => Ok(Rule::TreeMap {
                key: Box::new(Rule::String),
                value: Box::new(Rule::Value),
            }),
            _ => Err(Refusal::UnsupportedType),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Closure, FixedPayloadVariant, Refusal, derive};
    use crate::schema_validation::type_support::graph::{Body, Field, Graph, Id, Ty, Variant};
    use crate::schema_validation::type_support::{
        LastRelease, NominalRule, NormalRetirement, NormalRetirementRefusal, Rule,
    };
    use crate::schema_validation::work::storage_source_fixture;
    use std::collections::BTreeMap;
    use std::ptr::{eq, from_ref};

    fn owner(name: &str) -> Id {
        Id {
            module: "fake_module".into(),
            name: name.into(),
            arguments: Vec::new(),
        }
    }

    fn external(name: &'static str, arguments: Vec<Ty>) -> Ty {
        Ty::External(name, arguments)
    }

    fn field(name: &str, ty: Ty) -> Field {
        Field {
            name: name.into(),
            ty,
        }
    }

    fn fixture() -> Graph {
        let child = owner("FakeChild");
        let parent = owner("FakeParent");
        Graph {
            roots: vec![parent.clone()],
            nodes: BTreeMap::from([
                (
                    child.clone(),
                    Body::Struct(vec![field(
                        "code",
                        external("core::primitive::u32", vec![]),
                    )]),
                ),
                (
                    parent,
                    Body::Struct(vec![
                        field("message", external("std::string::String", vec![])),
                        field(
                            "children",
                            external("std::vec::Vec", vec![Ty::Own(child.clone())]),
                        ),
                        field(
                            "optional",
                            external("core::option::Option", vec![Ty::Own(child.clone())]),
                        ),
                        field("boxed", external("std::boxed::Box", vec![Ty::Own(child)])),
                        field("json", external("serde_json::Value", vec![])),
                    ]),
                ),
            ]),
        }
    }

    fn schema_owner(module: &str, name: &str) -> Id {
        Id {
            module: module.into(),
            name: name.into(),
            arguments: Vec::new(),
        }
    }

    fn caller_storage_graph() -> Graph {
        let imp = schema_owner("auctioneer_openrtb::types::bid_request", "Imp");
        let request = schema_owner("auctioneer_openrtb::types::bid_request", "BidRequest");
        let report = schema_owner("auctioneer_exchange::response", "ErrorEntry");
        let scoped = schema_owner("auctioneer_exchange::split", "PerBidderRequest");
        let key = schema_owner("auctioneer_provider::types", "BidderName");
        let prepared = schema_owner("auctioneer_openrtb::normalized", "NormalizedBidRequest");
        Graph {
            roots: vec![
                imp.clone(),
                request.clone(),
                report.clone(),
                scoped.clone(),
                prepared.clone(),
            ],
            nodes: BTreeMap::from([
                (
                    prepared,
                    Body::Struct(vec![field("inner", Ty::Own(request.clone()))]),
                ),
                (imp.clone(), Body::Struct(Vec::new())),
                (
                    request.clone(),
                    Body::Struct(vec![field(
                        "imp",
                        external("std::vec::Vec", vec![Ty::Own(imp)]),
                    )]),
                ),
                (
                    report,
                    Body::Struct(vec![
                        field("code", external("core::primitive::i32", vec![])),
                        field("message", external("std::string::String", vec![])),
                    ]),
                ),
                (
                    scoped,
                    Body::Struct(vec![
                        field("bidder", Ty::Own(key.clone())),
                        field("request", Ty::Own(request)),
                    ]),
                ),
                (
                    key,
                    Body::Struct(vec![field(
                        "0",
                        external(
                            "std::boxed::Box",
                            vec![external("core::primitive::str", vec![])],
                        ),
                    )]),
                ),
            ]),
        }
    }

    #[test]
    fn caller_storage_joins_original_sites_to_paired_owners_without_closing_other_duties() {
        use crate::schema_validation::type_support::{
            CallerStorageBound, CallerStorageClosure, CallerStorageRequirement, SchemaLifeEffect,
        };
        let caller = storage_source_fixture();
        let graph = caller_storage_graph();
        let closure = derive(&graph).unwrap();
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        let joined: CallerStorageClosure<'_> = normal.bind_caller_storage(&caller).unwrap();
        assert!(eq(from_ref(joined.retirement().graph), from_ref(&graph)));
        assert!(eq(
            from_ref(joined.retirement().closure),
            from_ref(&closure)
        ));
        assert_eq!(joined.retirement().last_release(), LastRelease::Unresolved);
        assert_eq!(
            joined.fields().request().id(),
            &schema_owner("auctioneer_openrtb::types::bid_request", "BidRequest")
        );
        assert_eq!(
            joined.fields().impression().id(),
            &schema_owner("auctioneer_openrtb::types::bid_request", "Imp")
        );
        assert_eq!(joined.fields().message_field(), &Rule::String);
        assert_eq!(joined.source(), caller.storage_source().unwrap());
        assert_eq!(
            joined
                .protocols()
                .iter()
                .map(super::BoundSourceLifeRule::effect)
                .collect::<Vec<_>>(),
            [
                SchemaLifeEffect::VacantEntryAndEagerKey,
                SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind,
                SchemaLifeEffect::PushTransfersOrRetiresItsInitializedArgumentOnUnwind,
                SchemaLifeEffect::RetainDriverRetiresRejectedImpAndGuardPreservesSuffix,
                SchemaLifeEffect::BorrowReturnDoesNotRetireRequest,
                SchemaLifeEffect::ExpiryEnvironmentBorrowsCallerOwners,
                SchemaLifeEffect::EnclosingScopedVectorOwnsSchemaUnwind,
                SchemaLifeEffect::MixedReportingTransferNotRetirement,
            ]
        );
        assert_eq!(
            joined.requirements(),
            [
                CallerStorageRequirement::CompilerStdBackendAbiChecksPanicAndFeatures,
                CallerStorageRequirement::BorrowedAndScopedRequestStorageCharge,
                CallerStorageRequirement::RequestedKeyBytesAndImpressionCapBinding,
                CallerStorageRequirement::CoordinatorAndScalarOperandStorage,
                CallerStorageRequirement::GeneratedTemporarySerialRelease,
            ]
        );
        assert_caller_coverage_operands(&joined, &caller);
        assert!(
            matches!(joined.requested_bytes_upper(), CallerStorageBound::Multiply(parts)
            if matches!(parts.as_slice(), [CallerStorageBound::CallerCap(cap), CallerStorageBound::Add(owned)]
                if cap == joined.source().bidders()
                && matches!(owned.first(), Some(CallerStorageBound::PreparedRootKeyBytes(bytes))
                    if bytes == joined.source().key_bytes())))
        );
    }

    #[test]
    fn toy_caller_reporting_retains_the_complete_symbolic_allocation_recipe() {
        use super::CallerStorageBound::{
            Add, CallerCap, Inline, Literal, Maximum, Multiply, PreparedRootKeyBytes, ReportingNode,
        };
        let caller = storage_source_fixture();
        let graph = caller_storage_graph();
        let closure = derive(&graph).unwrap();
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        let joined = normal.bind_caller_storage(&caller).unwrap();
        let source = joined.source();
        let message_bytes = source
            .fixed_messages()
            .iter()
            .map(|(_, bytes)| *bytes)
            .max()
            .unwrap();
        let entry = joined.fields().report().id().clone();
        let key = joined.fields().key().id().clone();
        let pushes = Maximum(vec![Literal(1), CallerCap(source.impressions().clone())]);
        let expected = Multiply(vec![
            CallerCap(source.bidders().clone()),
            Add(vec![
                PreparedRootKeyBytes(source.key_bytes().clone()),
                Multiply(vec![
                    Literal(66),
                    ReportingNode {
                        key,
                        entry: entry.clone(),
                    },
                ]),
                Multiply(vec![pushes.clone(), Literal(message_bytes)]),
                Multiply(vec![
                    Literal(2),
                    Maximum(vec![Literal(8), Multiply(vec![Literal(2), pushes])]),
                    Inline(entry),
                ]),
            ]),
        ]);
        // Symbolic identities/operations only, never assigned target sizes.
        assert_eq!(joined.requested_bytes_upper(), &expected);
    }

    fn assert_caller_coverage_operands(
        joined: &super::CallerStorageClosure<'_>,
        caller: &super::CallerInspection,
    ) {
        use crate::schema_validation::type_support::CallerCoverageOperands;
        let inputs = caller.storage_coverage_inputs().unwrap();
        let coverage: CallerCoverageOperands = joined.source_coverage(&inputs).unwrap();
        let borrowed = coverage.borrowed_storage();
        assert_eq!(
            coverage.populations().impressions(),
            joined.source().impressions()
        );
        assert_eq!(coverage.populations().bidders(), joined.source().bidders());
        assert_eq!(
            coverage.reporting_requested_bytes(),
            joined.requested_bytes_upper()
        );
        assert_eq!(borrowed.nodes_upper(), joined.source().scoped_nodes());
        assert_eq!(coverage.imp_preservation(), inputs.imp_preservation());
        assert_eq!(
            coverage.imp_preservation().impressions_upper(),
            joined.source().impressions()
        );
        assert_eq!(
            coverage.imp_preservation().imp_nodes_upper(),
            borrowed.nodes_upper()
        );
        assert_eq!(coverage.imp_preservation().identities().len(), 5);
        assert_eq!(coverage.imp_preservation().removals().len(), 3);
        assert_eq!(borrowed.key_bytes(), joined.source().key_bytes());
        assert_eq!(borrowed.borrow(), inputs.lineage().borrow());
        assert_eq!(borrowed.source_limits(), joined.source().request_limits());
        assert_eq!(
            borrowed.owners()[0],
            &schema_owner("auctioneer_openrtb::normalized", "NormalizedBidRequest")
        );
        assert_eq!(
            borrowed.owner_fields()[0],
            &Rule::Own(joined.fields().request().id().clone())
        );
        let other = storage_source_fixture();
        let other_inputs = other.storage_coverage_inputs().unwrap();
        assert_eq!(
            joined.source_coverage(&other_inputs).map(|_| ()),
            Err(super::SchemaFieldBindingRefusal::PopulationCorrespondence)
        );
    }

    #[test]
    fn caller_storage_refuses_changed_concrete_message_or_key_payload() {
        use crate::schema_validation::type_support::SchemaFieldBindingRefusal;
        let caller = storage_source_fixture();
        for (id, field_name, replacement) in [
            (
                schema_owner("auctioneer_exchange::response", "ErrorEntry"),
                "message",
                external("core::primitive::u32", vec![]),
            ),
            (
                schema_owner("auctioneer_provider::types", "BidderName"),
                "0",
                external(
                    "std::boxed::Box",
                    vec![external("serde_json::value::RawValue", vec![])],
                ),
            ),
        ] {
            let mut graph = caller_storage_graph();
            let Body::Struct(fields) = graph.nodes.get_mut(&id).unwrap() else {
                panic!("caller graph fixture");
            };
            fields
                .iter_mut()
                .find(|field| field.name == field_name)
                .unwrap()
                .ty = replacement;
            let closure = derive(&graph).unwrap();
            let normal = NormalRetirement::new(&graph, &closure).unwrap();
            assert_eq!(
                normal.bind_caller_storage(&caller).map(|_| ()),
                Err(SchemaFieldBindingRefusal::SourceRuleMismatch)
            );
        }
    }

    #[test]
    fn caller_field_join_rejects_rule_only_and_source_only_field_changes() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        assert_eq!(
            normal.bind_message_field(&owner("FakeParent")),
            Ok(&Rule::String)
        );
        let mut changed_rules = closure.clone();
        let NominalRule::Struct(rule_fields) =
            changed_rules.nodes.get_mut(&owner("FakeParent")).unwrap()
        else {
            panic!("fixture struct");
        };
        rule_fields
            .iter_mut()
            .find(|(name, _)| name == "message")
            .unwrap()
            .1 = Rule::Scalar;
        let changed_rules_view = NormalRetirement::new(&graph, &changed_rules).unwrap();
        assert_eq!(
            changed_rules_view.bind_message_field(&owner("FakeParent")),
            Err(super::SchemaFieldBindingRefusal::SourceRuleMismatch)
        );
        // Retrieving a pair is not acceptance. The caller-specific join must
        // require String on both sides, including a changed source with a
        // stale normalized String rule.
        let mut changed_source = graph.clone();
        let Body::Struct(source_fields) =
            changed_source.nodes.get_mut(&owner("FakeParent")).unwrap()
        else {
            panic!("fixture struct");
        };
        source_fields
            .iter_mut()
            .find(|field| field.name == "message")
            .unwrap()
            .ty = external("core::primitive::u32", vec![]);
        let changed_source_view = NormalRetirement::new(&changed_source, &closure).unwrap();
        assert_eq!(
            changed_source_view.bind_message_field(&owner("FakeParent")),
            Err(super::SchemaFieldBindingRefusal::SourceRuleMismatch)
        );
        assert_eq!(
            changed_source_view.paired_field(&owner("FakeParent"), "missing"),
            Err(super::SchemaFieldBindingRefusal::FieldShape)
        );
    }

    #[test]
    fn default_release_storage_classifies_without_runtime_counts_or_depth() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        let effects = super::release_storage_effects(&graph, &closure).unwrap();
        assert_eq!(
            effects.iter().collect::<Vec<_>>(),
            graph.nodes.keys().collect::<Vec<_>>()
        );
        for owner in graph.nodes.keys() {
            assert_eq!(
                super::release_storage_effect(&effects, owner),
                Ok(super::RequestedHeapReleaseEffect::ReleaseExistingOnly)
            );
        }
        // Type/profile eligibility is not a source population, cleanup price,
        // last-release schedule, allocator-body bound or target layout fact.
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        assert_eq!(normal.last_release(), LastRelease::Unresolved);
    }

    #[test]
    fn default_release_storage_refuses_stale_or_unknown_ownership() {
        let graph = fixture();
        let mut stale = derive(&graph).unwrap();
        let NominalRule::Struct(fields) = stale.nodes.get_mut(&owner("FakeParent")).unwrap() else {
            panic!("fixture parent");
        };
        fields
            .iter_mut()
            .find(|(name, _)| name == "message")
            .unwrap()
            .1 = Rule::Scalar;
        assert_eq!(
            super::release_storage_effects(&graph, &stale),
            Err(super::ReleaseStorageRefusal::SourceRulePair)
        );
        let mut unknown = fixture();
        unknown.nodes.insert(
            owner("FakeChild"),
            Body::Struct(vec![field(
                "shared",
                external(
                    "std::sync::Arc",
                    vec![external("std::string::String", vec![])],
                ),
            )]),
        );
        let original = derive(&graph).unwrap();
        assert_eq!(
            super::release_storage_effects(&unknown, &original),
            Err(super::ReleaseStorageRefusal::SourceRulePair)
        );
    }

    #[test]
    fn normal_retirement_borrows_existing_roots_and_rules_with_last_release_open() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        let normal = NormalRetirement::new(&graph, &closure).unwrap();
        assert_eq!(normal.roots(), &[owner("FakeParent")]);
        let root: &Id = &normal.roots()[0];
        let arguments: &[Ty] = &root.arguments;
        assert!(arguments.is_empty());
        assert_eq!(normal.nodes(), closure.nodes());
        assert_eq!(
            normal.nodes().get(&owner("FakeChild")),
            Some(&NominalRule::Struct(vec![("code".into(), Rule::Scalar)]))
        );
        assert_eq!(normal.last_release(), LastRelease::Unresolved);
    }

    #[test]
    fn normal_retirement_refuses_an_unpaired_source_or_root() {
        let graph = fixture();
        let closure = derive(&graph).unwrap();
        assert_eq!(NormalRetirement::new(&graph, &closure).map(|_| ()), Ok(()));
        let mut missing_source = graph.clone();
        assert!(missing_source.nodes.remove(&owner("FakeChild")).is_some());
        assert!(matches!(
            NormalRetirement::new(&missing_source, &closure),
            Err(NormalRetirementRefusal::Correspondence)
        ));
        let mut missing_root = closure.clone();
        missing_root.roots.clear();
        assert!(matches!(
            NormalRetirement::new(&graph, &missing_root),
            Err(NormalRetirementRefusal::Correspondence)
        ));
        assert_eq!(NormalRetirement::new(&graph, &closure).map(|_| ()), Ok(()));
    }

    fn debug_signal_graph() -> Graph {
        let id = Id {
            module: "auctioneer_openrtb::ext::request_prebid".into(),
            name: "DebugSignal".into(),
            arguments: vec![],
        };
        Graph {
            roots: vec![id.clone()],
            nodes: BTreeMap::from([(
                id,
                Body::Enum(vec![
                    Variant {
                        name: "Int".into(),
                        fields: vec![field("0", external("core::primitive::i32", vec![]))],
                    },
                    Variant {
                        name: "Bool".into(),
                        fields: vec![field("0", external("core::primitive::bool", vec![]))],
                    },
                ]),
            )]),
        }
    }

    #[test]
    fn retirement_exact_debug_signal_preserves_typed_alternatives() {
        let graph = debug_signal_graph();
        let id = Id {
            module: "auctioneer_openrtb::ext::request_prebid".into(),
            name: "DebugSignal".into(),
            arguments: vec![],
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![id.clone()],
                nodes: BTreeMap::from([(
                    id,
                    NominalRule::FixedPayloadEnum(vec![
                        FixedPayloadVariant {
                            name: "Int".into(),
                            fields: vec![(
                                "0".into(),
                                external("core::primitive::i32", vec![]),
                                Rule::Scalar,
                            )],
                        },
                        FixedPayloadVariant {
                            name: "Bool".into(),
                            fields: vec![(
                                "0".into(),
                                external("core::primitive::bool", vec![]),
                                Rule::Scalar,
                            )],
                        },
                    ]),
                )]),
            })
        );
    }

    #[test]
    fn retirement_exact_debug_signal_refuses_identity_shadow_and_shape_changes() {
        let original = debug_signal_graph();
        let id = original.roots[0].clone();
        let body = original.nodes[&id].clone();
        assert_eq!(derive(&original).map(|_| ()), Ok(()));
        let mut wrong_module = id.clone();
        wrong_module.module = "fake_module".into();
        let mut wrong_name = id.clone();
        wrong_name.name = "FakeScalar".into();
        let mut generic = id.clone();
        generic
            .arguments
            .push(external("core::primitive::u32", vec![]));
        for changed_id in [wrong_module, wrong_name, generic] {
            assert_eq!(
                derive(&Graph {
                    roots: vec![changed_id.clone()],
                    nodes: BTreeMap::from([(changed_id, body.clone())]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        for ty in [
            external("core::primitive::u32", vec![]),
            external("std::string::String", vec![]),
            external("fake_module::i32", vec![]),
            Ty::Own(owner("i32")),
            Ty::Parameter("T".into()),
            external(
                "core::primitive::i32",
                vec![external("core::primitive::u32", vec![])],
            ),
        ] {
            let mut changed = debug_signal_graph();
            let Body::Enum(variants) = changed.nodes.get_mut(&id).unwrap() else {
                panic!("DebugSignal fixture")
            };
            variants[0].fields[0].ty = ty;
            assert_eq!(derive(&changed), Err(Refusal::UnsupportedType));
        }
        let Body::Enum(variants) = &body else {
            panic!("DebugSignal fixture")
        };
        let mut shapes = vec![Body::Struct(vec![])];
        let mut wrong_tag = variants.clone();
        wrong_tag[0].name = "Other".into();
        shapes.push(Body::Enum(wrong_tag));
        let mut wrong_field = variants.clone();
        wrong_field[0].fields[0].name = "value".into();
        shapes.push(Body::Enum(wrong_field));
        let mut reversed = variants.clone();
        reversed.reverse();
        shapes.push(Body::Enum(reversed));
        let mut extra = variants.clone();
        extra.push(Variant {
            name: "Extra".into(),
            fields: vec![],
        });
        shapes.push(Body::Enum(extra));
        let mut unit = variants.clone();
        for variant in &mut unit {
            variant.fields.clear();
        }
        shapes.push(Body::Enum(unit));
        let mut extra_field = variants.clone();
        extra_field[0]
            .fields
            .push(field("1", external("core::primitive::i32", vec![])));
        shapes.push(Body::Enum(extra_field));
        for changed_body in shapes {
            assert_eq!(
                derive(&Graph {
                    roots: vec![id.clone()],
                    nodes: BTreeMap::from([(id.clone(), changed_body)]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        assert_eq!(derive(&debug_signal_graph()).map(|_| ()), Ok(()));
    }

    #[test]
    fn retirement_keeps_struct_fields_and_each_owned_child_rule() {
        let child = owner("FakeChild");
        let parent = owner("FakeParent");
        assert_eq!(
            derive(&fixture()),
            Ok(Closure {
                roots: vec![parent.clone()],
                nodes: BTreeMap::from([
                    (
                        child.clone(),
                        NominalRule::Struct(vec![("code".into(), Rule::Scalar)])
                    ),
                    (
                        parent,
                        NominalRule::Struct(vec![
                            ("message".into(), Rule::String),
                            (
                                "children".into(),
                                Rule::Vector(Box::new(Rule::Own(child.clone())))
                            ),
                            (
                                "optional".into(),
                                Rule::Option(Box::new(Rule::Own(child.clone())))
                            ),
                            ("boxed".into(), Rule::SizedBox(Box::new(Rule::Own(child)))),
                            ("json".into(), Rule::Value),
                        ])
                    ),
                ]),
            })
        );
    }

    #[test]
    fn retirement_refuses_unowned_recursive_or_unpriced_types() {
        let mut missing = fixture();
        assert!(missing.nodes.remove(&owner("FakeChild")).is_some());
        assert_eq!(derive(&missing), Err(Refusal::MissingOwner));

        let mut recursive = fixture();
        recursive.nodes.insert(
            owner("FakeChild"),
            Body::Struct(vec![field("parent", Ty::Own(owner("FakeParent")))]),
        );
        assert_eq!(derive(&recursive), Err(Refusal::RecursiveOwner));

        for ty in [
            external("fake_shared_owner", vec![]),
            external("core::primitive::fake_scalar", vec![]),
            external("core::primitive::u32", vec![Ty::Own(owner("FakeChild"))]),
            external("std::rc::Rc", vec![Ty::Own(owner("FakeChild"))]),
            external("std::sync::Arc", vec![Ty::Own(owner("FakeChild"))]),
            external("std::boxed::Box", vec![external("fake_unsized", vec![])]),
            external("core::primitive::str", vec![]),
            external("serde_json::RawValue", vec![]),
            external("core::option::Option", vec![]),
            external(
                "std::vec::Vec",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "std::boxed::Box",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "std::collections::BTreeMap",
                vec![
                    external("std::string::String", vec![]),
                    external("serde_json::Value", vec![]),
                    external("fake_allocator", vec![]),
                ],
            ),
            external(
                "serde_json::Map",
                vec![
                    external("core::primitive::u32", vec![]),
                    external("serde_json::Value", vec![]),
                ],
            ),
            external(
                "serde_json::Number",
                vec![external("core::primitive::u32", vec![])],
            ),
            external(
                "serde_json::Value",
                vec![external("core::primitive::u32", vec![])],
            ),
            external("serde_json::value::RawValue", vec![]),
            Ty::Parameter("T".into()),
        ] {
            let mut unsupported = fixture();
            unsupported
                .nodes
                .insert(owner("FakeChild"), Body::Struct(vec![field("value", ty)]));
            assert_eq!(derive(&unsupported), Err(Refusal::UnsupportedType));
        }
        let mut duplicate_roots = fixture();
        duplicate_roots.roots.push(owner("FakeParent"));
        assert_eq!(derive(&duplicate_roots), Err(Refusal::MissingOwner));
        let mut no_roots = fixture();
        no_roots.roots.clear();
        assert_eq!(derive(&no_roots), Err(Refusal::MissingOwner));
        let mut missing_root = fixture();
        missing_root.roots.push(owner("FakeMissingRoot"));
        assert_eq!(derive(&missing_root), Err(Refusal::MissingOwner));

        for ty in [
            external("std::boxed::Box", vec![Ty::Own(owner("FakeParent"))]),
            external("core::option::Option", vec![Ty::Own(owner("FakeParent"))]),
        ] {
            let mut recursive_box = fixture();
            recursive_box
                .nodes
                .insert(owner("FakeChild"), Body::Struct(vec![field("parent", ty)]));
            assert_eq!(derive(&recursive_box), Err(Refusal::RecursiveOwner));
        }
        let mut duplicate_field = fixture();
        duplicate_field.nodes.insert(
            owner("FakeChild"),
            Body::Struct(vec![
                field("code", external("core::primitive::u32", vec![])),
                field("code", external("core::primitive::u32", vec![])),
            ]),
        );
        assert_eq!(derive(&duplicate_field), Err(Refusal::UnsupportedType));
        assert!(
            derive(&fixture()).is_ok(),
            "restored owners remain supported"
        );
    }

    #[test]
    fn retirement_maps_keep_keys_values_and_raw_string_owners() {
        let root = owner("FakeMap");
        let graph = Graph {
            roots: vec![root.clone()],
            nodes: BTreeMap::from([(
                root.clone(),
                Body::Struct(vec![
                    field(
                        "map",
                        external(
                            "std::collections::BTreeMap",
                            vec![
                                external("std::string::String", vec![]),
                                external("serde_json::Value", vec![]),
                            ],
                        ),
                    ),
                    field(
                        "raw",
                        external(
                            "std::boxed::Box",
                            vec![external("serde_json::value::RawValue", vec![])],
                        ),
                    ),
                    field(
                        "name",
                        external(
                            "std::boxed::Box",
                            vec![external("core::primitive::str", vec![])],
                        ),
                    ),
                    field(
                        "serde_map",
                        external(
                            "serde_json::Map",
                            vec![
                                external("std::string::String", vec![]),
                                external("serde_json::Value", vec![]),
                            ],
                        ),
                    ),
                    field("number", external("serde_json::Number", vec![])),
                    field(
                        "scalar_box",
                        external(
                            "std::boxed::Box",
                            vec![external("core::primitive::u32", vec![])],
                        ),
                    ),
                ]),
            )]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![root.clone()],
                nodes: BTreeMap::from([(
                    root,
                    NominalRule::Struct(vec![
                        (
                            "map".into(),
                            Rule::TreeMap {
                                key: Box::new(Rule::String),
                                value: Box::new(Rule::Value)
                            }
                        ),
                        ("raw".into(), Rule::RawString),
                        ("name".into(), Rule::RawString),
                        (
                            "serde_map".into(),
                            Rule::TreeMap {
                                key: Box::new(Rule::String),
                                value: Box::new(Rule::Value)
                            }
                        ),
                        ("number".into(), Rule::Number),
                        ("scalar_box".into(), Rule::SizedBox(Box::new(Rule::Scalar))),
                    ])
                )]),
            })
        );
    }

    #[test]
    fn retirement_enum_rule_accepts_only_fixed_tags_or_the_exact_json_field() {
        let scalar = owner("FakeScalar");
        let graph = Graph {
            roots: vec![scalar.clone()],
            nodes: BTreeMap::from([(
                scalar.clone(),
                Body::Enum(vec![
                    Variant {
                        name: "A".into(),
                        fields: vec![],
                    },
                    Variant {
                        name: "B".into(),
                        fields: vec![],
                    },
                ]),
            )]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![scalar.clone()],
                nodes: BTreeMap::from([(scalar.clone(), NominalRule::ScalarEnum)]),
            })
        );
        let mut empty_enum = graph.clone();
        empty_enum.nodes.insert(scalar.clone(), Body::Enum(vec![]));
        assert_eq!(derive(&empty_enum), Err(Refusal::UnsupportedType));
        let mut generic_scalar = scalar.clone();
        generic_scalar
            .arguments
            .push(external("core::primitive::u32", vec![]));
        let generic_enum = Graph {
            roots: vec![generic_scalar.clone()],
            nodes: BTreeMap::from([(generic_scalar, graph.nodes[&scalar].clone())]),
        };
        assert_eq!(derive(&generic_enum), Err(Refusal::UnsupportedType));
        let mut duplicate_tags = graph.clone();
        duplicate_tags.nodes.insert(
            scalar.clone(),
            Body::Enum(vec![
                Variant {
                    name: "A".into(),
                    fields: vec![],
                },
                Variant {
                    name: "A".into(),
                    fields: vec![],
                },
            ]),
        );
        assert_eq!(derive(&duplicate_tags), Err(Refusal::UnsupportedType));
        let mut payload = graph;
        let Body::Enum(variants) = payload.nodes.get_mut(&scalar).unwrap() else {
            panic!("fixed enum fixture");
        };
        variants[0]
            .fields
            .push(field("value", external("core::primitive::u32", vec![])));
        assert_eq!(derive(&payload), Err(Refusal::UnsupportedType));
    }

    #[test]
    fn retirement_json_field_preserves_only_its_active_payload() {
        let id = Id {
            module: "auctioneer_openrtb::types::field".into(),
            name: "JsonField".into(),
            arguments: vec![external("core::primitive::u32", vec![])],
        };
        let body = Body::Enum(vec![
            Variant {
                name: "Missing".into(),
                fields: vec![],
            },
            Variant {
                name: "Null".into(),
                fields: vec![],
            },
            Variant {
                name: "Value".into(),
                fields: vec![field("0", external("core::primitive::u32", vec![]))],
            },
        ]);
        let graph = Graph {
            roots: vec![id.clone()],
            nodes: BTreeMap::from([(id.clone(), body.clone())]),
        };
        assert_eq!(
            derive(&graph),
            Ok(Closure {
                roots: vec![id.clone()],
                nodes: BTreeMap::from([(
                    id.clone(),
                    NominalRule::JsonField {
                        payload: Rule::Scalar
                    }
                )]),
            })
        );
        assert_json_field_drifts(&graph, &id, &body);
    }

    fn assert_json_field_drifts(graph: &Graph, id: &Id, body: &Body) {
        for changed in ["WrongJsonField", "Value"] {
            let mut wrong_id = id.clone();
            wrong_id.name = changed.into();
            let wrong = Graph {
                roots: vec![wrong_id.clone()],
                nodes: BTreeMap::from([(wrong_id, body.clone())]),
            };
            assert_eq!(derive(&wrong), Err(Refusal::UnsupportedType));
        }
        let mut wrong_module = id.clone();
        wrong_module.module = "fake_module".into();
        assert_eq!(
            derive(&Graph {
                roots: vec![wrong_module.clone()],
                nodes: BTreeMap::from([(wrong_module, body.clone())]),
            }),
            Err(Refusal::UnsupportedType)
        );
        for arguments in [
            vec![],
            vec![external("core::primitive::u64", vec![])],
            vec![
                external("core::primitive::u32", vec![]),
                external("core::primitive::u32", vec![]),
            ],
            vec![Ty::Parameter("T".into())],
        ] {
            let mut changed_id = id.clone();
            changed_id.arguments = arguments;
            assert_eq!(
                derive(&Graph {
                    roots: vec![changed_id.clone()],
                    nodes: BTreeMap::from([(changed_id, body.clone())]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        let Body::Enum(original_variants) = &body else {
            panic!("JsonField fixture")
        };
        let mut shapes = Vec::new();
        let mut renamed = original_variants.clone();
        renamed[0].name = "Absent".into();
        shapes.push(renamed);
        let mut missing_payload = original_variants.clone();
        missing_payload[0]
            .fields
            .push(field("0", external("core::primitive::u32", vec![])));
        shapes.push(missing_payload);
        let mut wrong_field = original_variants.clone();
        wrong_field[2].fields[0].name = "payload".into();
        shapes.push(wrong_field);
        let mut wrong_payload = original_variants.clone();
        wrong_payload[2].fields[0].ty = external("core::primitive::u64", vec![]);
        shapes.push(wrong_payload);
        let mut extra_variant = original_variants.clone();
        extra_variant.push(Variant {
            name: "Extra".into(),
            fields: vec![],
        });
        shapes.push(extra_variant);
        for variants in shapes {
            assert_eq!(
                derive(&Graph {
                    roots: vec![id.clone()],
                    nodes: BTreeMap::from([(id.clone(), Body::Enum(variants))]),
                }),
                Err(Refusal::UnsupportedType)
            );
        }
        assert!(
            derive(graph).is_ok(),
            "restored JsonField remains supported"
        );
    }
}
