//! Conditional own-source Counter/input facts, not dependency-cost authority.
//!
//! Only Auctioneer's `native/input/json_size` snapshots are matched here. Scalar
//! serialization and the provided std Write protocol cross the reviewed S1/S2
//! boundary; no serde, formatter, string, slice or std body is interpreted.
//! The Counter protocol below is conditional on that request protocol, not a
//! bound on the serializer's request population or ordinary helper work.
//! Raw bounds cover only prechecked strings/keys reaching serialization,
//! including a final serialization whose byte charge fails. Rejected precheck
//! operands are excluded. Compact-JSON scalar semantics remain a dependency
//! premise, not a theorem supplied by the Counter body or literal witnesses.
//! The actual S1/S2 technical identity join remains missing even at zero calls.

use crate::schema_build::{RegistryProjection, schema_regex_vendor::VerifiedSource};
use crate::schema_validation::handoff::SourceInputs;
use crate::schema_validation::operations::premises::{self, Refusal as DependencyRefusal};
use crate::schema_validation::operations::source_syntax::OriginalCall;
use crate::schema_validation::work::{self, AttemptContext, ContextSources, SchemaInputLimits};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::schema_validation) enum SourceUnit {
    Native,
    Input,
    JsonSize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SourceData {
    unit: SourceUnit,
    path: PathBuf,
    before: Vec<u8>,
    after: Vec<u8>,
    sha256: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Roots {
    workspace: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::schema_validation::work) struct ScalarData {
    roots: Roots,
    sources: Vec<SourceData>,
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) struct ScalarContract {
    raw_utf8_with_quotes_upper: u64,
    writes_per_nonempty_request_upper: u64,
    writes_per_empty_request_upper: u64,
    interrupted_retries_upper: u64,
    required_sources: BTreeSet<SourceUnit>,
    unresolved: Vec<&'static str>,
    dependency_premise_binding: Option<String>,
}

impl ScalarContract {
    pub(in crate::schema_validation) fn current_profile(&self) -> premises::CurrentScalarProfile {
        premises::CurrentScalarProfile {
            raw_utf8_with_quotes_upper: self.raw_utf8_with_quotes_upper,
            writes_per_nonempty_request_upper: self.writes_per_nonempty_request_upper,
            writes_per_empty_request_upper: self.writes_per_empty_request_upper,
            interrupted_retries_upper: self.interrupted_retries_upper,
            required_sources: [
                self.required_sources.contains(&SourceUnit::Native),
                self.required_sources.contains(&SourceUnit::Input),
                self.required_sources.contains(&SourceUnit::JsonSize),
            ],
        }
    }

    pub(in crate::schema_validation) fn raw_utf8_with_quotes_upper(&self) -> u64 {
        self.raw_utf8_with_quotes_upper
    }
    pub(in crate::schema_validation) fn writes_per_nonempty_request_upper(&self) -> u64 {
        self.writes_per_nonempty_request_upper
    }
    pub(in crate::schema_validation) fn writes_per_empty_request_upper(&self) -> u64 {
        self.writes_per_empty_request_upper
    }
    pub(in crate::schema_validation) fn interrupted_retries_upper(&self) -> u64 {
        self.interrupted_retries_upper
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum Refusal {
    DependencyProfile(DependencyRefusal),
    ContextSourceMismatch(SourceUnit),
    NativeLimitsMismatch,
    MissingSourceProof,
    MissingSource(SourceUnit),
    DuplicateSource(SourceUnit),
    SourcePath(SourceUnit),
    SourceChanged(SourceUnit),
    SourceShape(SourceUnit),
    Overflow,
}

// Observe original call records only after the existing scalar/context source
// checks. These labels and complete records remain DATA, not a dependency
// effect, binding or source-completion capability. Keep fields untouched.
pub(in crate::schema_validation) fn scalar_source_dispositions(
    calls: &BTreeMap<String, Vec<OriginalCall>>,
) -> Result<Vec<work::ScalarSourceDisposition>, Refusal> {
    let mut string = None;
    let mut scalar = None;
    for (owner, function_calls) in calls {
        for call in function_calls {
            if call.callee != "serialized_json_bytes" {
                continue;
            }
            if call.function != *owner {
                return Err(Refusal::SourceShape(SourceUnit::Input));
            }
            let slot = match owner.as_str() {
                "Input::InputMeasurement::charge_string" => &mut string,
                "Input::InputMeasurement::visit" => &mut scalar,
                _ => return Err(Refusal::SourceShape(SourceUnit::Input)),
            };
            if slot.replace(call.clone()).is_some() {
                return Err(Refusal::SourceShape(SourceUnit::Input));
            }
        }
    }
    let (Some(text), Some(value)) = (string, scalar) else {
        return Err(Refusal::MissingSourceProof);
    };
    Ok(vec![
        work::ScalarSourceDisposition::PrecheckedStringOrKey(text),
        work::ScalarSourceDisposition::NullBoolNumber(value),
    ])
}

// Conditional protocol DATA from an enclosing source window, never a complete
// S1/S2 binding, dependency effect or qualified receipt.
pub(in crate::schema_validation) fn derive_current_sources(
    sources: &ContextSources<'_>,
    registry: &RegistryProjection,
    engine: &VerifiedSource,
    features: &[String],
    attempts: u64,
) -> Result<ScalarContract, Refusal> {
    premises::validate_dependencies(registry, engine, features)
        .map_err(Refusal::DependencyProfile)?;
    let matched =
        work::context::checked_definitions(sources).map_err(|error| source_error(&error))?;
    derive_checked_sources(matched.limits, attempts)
}

#[cfg(test)]
fn derive_scalar_sources(
    data: &ScalarData,
    limits: SchemaInputLimits,
    attempts: u64,
) -> Result<ScalarContract, Refusal> {
    let sources = Sources::check(data)?;
    let extracted = extract_native_limits(&sources)?;
    if extracted != limits {
        return Err(Refusal::SourceShape(SourceUnit::Native));
    }
    derive_checked_sources(extracted, attempts)
}

// This joins conditional own-source DATA only. The actual source window and
// the reviewed dependency packet/artifact join retain their existing owners.
pub(super) fn derive_prefix_sources(
    context: &AttemptContext<'_>,
    data: &ScalarData,
    attempts: u64,
) -> Result<ScalarContract, Refusal> {
    let sources = Sources::check(data)?;
    for (unit, expected) in [
        (SourceUnit::Native, context.sources.native),
        (SourceUnit::Input, context.sources.input),
        (SourceUnit::JsonSize, context.sources.json_size),
    ] {
        if sources.bytes(unit) != expected {
            return Err(Refusal::ContextSourceMismatch(unit));
        }
    }
    let limits = extract_native_limits(&sources)?;
    if limits != context.native_input_limits {
        return Err(Refusal::NativeLimitsMismatch);
    }
    derive_checked_sources(limits, attempts)
}

fn derive_checked_sources(
    limits: SchemaInputLimits,
    attempts: u64,
) -> Result<ScalarContract, Refusal> {
    let raw_utf8_with_quotes_upper = attempts
        .checked_mul(limits.serialized_bytes)
        .ok_or(Refusal::Overflow)?;
    // The matched Counter consumes the full offered slice or returns overflow,
    // never Interrupted. Under the provided Write request protocol, a nonempty
    // request therefore needs at most one write; an empty request needs none.
    // These are conditional per-request facts, not S1/S2 invocation costs.
    Ok(ScalarContract {
        raw_utf8_with_quotes_upper,
        writes_per_nonempty_request_upper: 1,
        writes_per_empty_request_upper: 0,
        interrupted_retries_upper: 0,
        required_sources: BTreeSet::from([
            SourceUnit::Native,
            SourceUnit::Input,
            SourceUnit::JsonSize,
        ]),
        unresolved: vec![
            "S1/S2 actual dependency identity/features/call-profile join",
            "S1/S2 serializer/formatter work and writer-invocation effects",
            "std Write provided-method request protocol binding",
            "caller-owned map height/navigation",
            "ordinary error/unwind cleanup",
            "whole-operation dependency stack facts",
        ],
        dependency_premise_binding: None,
    })
}

struct Sources<'a> {
    native: &'a [u8],
    input: &'a [u8],
    json_size: &'a [u8],
}

impl<'a> Sources<'a> {
    // Validate only supplied own-source windows. No registry/sysroot reader,
    // package resolver, feature selector or substitute premise is constructed.
    fn check(data: &'a ScalarData) -> Result<Self, Refusal> {
        let check = |unit, relative: &str| {
            let path = data.roots.workspace.join(relative);
            SourceInputs::checked_record_data(
                data.sources.iter().map(|source| {
                    (
                        source.unit,
                        (
                            source.path.as_path(),
                            source.before.as_slice(),
                            source.after.as_slice(),
                            source.sha256.as_str(),
                        ),
                    )
                }),
                &unit,
                path.is_absolute().then_some(path.as_path()),
                (
                    Refusal::MissingSource(unit),
                    Refusal::DuplicateSource(unit),
                    Refusal::SourcePath(unit),
                    Refusal::SourceChanged(unit),
                ),
            )
            .map(|(_, bytes, _)| bytes)
        };
        Ok(Self {
            native: check(
                SourceUnit::Native,
                "crates/auctioneer-bidder/src/schema/native.rs",
            )?,
            input: check(
                SourceUnit::Input,
                "crates/auctioneer-bidder/src/schema/input.rs",
            )?,
            json_size: check(
                SourceUnit::JsonSize,
                "crates/auctioneer-runtime/src/json_size.rs",
            )?,
        })
    }

    fn bytes(&self, unit: SourceUnit) -> &[u8] {
        match unit {
            SourceUnit::Native => self.native,
            SourceUnit::Input => self.input,
            SourceUnit::JsonSize => self.json_size,
        }
    }
}

fn extract_native_limits(sources: &Sources<'_>) -> Result<SchemaInputLimits, Refusal> {
    // Reuse the existing source-recipe owner, not a copied input recognizer.
    // Other fixed context operands remain conditional owner data; this opens
    // no JSON binding, descriptor constructor or actual-source window.
    let context = ContextSources {
        native: sources.bytes(SourceUnit::Native),
        input: sources.bytes(SourceUnit::Input),
        json_size: sources.bytes(SourceUnit::JsonSize),
        json_field: work::JSON_FIELD,
        budget: work::BUDGET,
        exchange_schema: work::EXCHANGE_SCHEMA,
        exchange_run: work::EXCHANGE_RUN,
        exchange_split: work::EXCHANGE_SPLIT,
        exchange_limits: work::EXCHANGE_LIMITS,
        dispatch_generator: work::DISPATCH_GENERATOR,
        formats: work::FORMATS,
    };
    work::context::check_recipes(&context).map_err(|error| source_error(&error))
}

fn source_error(error: &work::Refusal) -> Refusal {
    use crate::schema_validation::work::SourceRole;
    match error {
        work::Refusal::SourceShape(SourceRole::Native) => Refusal::SourceShape(SourceUnit::Native),
        work::Refusal::SourceShape(SourceRole::Input) => Refusal::SourceShape(SourceUnit::Input),
        work::Refusal::SourceShape(SourceRole::JsonSize) => {
            Refusal::SourceShape(SourceUnit::JsonSize)
        }
        work::Refusal::SourceShape(
            SourceRole::Budget
            | SourceRole::JsonField
            | SourceRole::ExchangeSchema
            | SourceRole::ExchangeRun
            | SourceRole::ExchangeSplit
            | SourceRole::ExchangeLimits
            | SourceRole::DispatchGenerator
            | SourceRole::Formats,
        )
        | work::Refusal::UnsupportedContext
        | work::Refusal::BindingMismatch
        | work::Refusal::MissingCallerFact(_)
        | work::Refusal::UnsupportedNativePath
        | work::Refusal::NoSourceLeafDuty(_)
        | work::Refusal::MissingRuntimeLemma(_)
        | work::Refusal::InputRejected(_)
        | work::Refusal::Overflow
        | work::Refusal::ScalarSource(_) => Refusal::MissingSourceProof,
    }
}

#[cfg(test)]
pub(in crate::schema_validation::work) mod fixture;

#[cfg(test)]
mod tests {
    use super::fixture::{SOURCES, changed, digest, fixture, implementation_body, row, syntax};
    use super::{
        Refusal, ScalarContract, ScalarData, SchemaInputLimits, SourceUnit, derive_current_sources,
        derive_scalar_sources, scalar_source_dispositions,
    };
    use crate::schema_validation::operations::premises::tests::{
        engine_features_fixture, engine_fixture, registry_fixture,
    };
    use crate::schema_validation::operations::premises::{
        self, Qualification, Refusal as PremiseRefusal,
    };
    use crate::schema_validation::operations::source_syntax::OriginalCall;
    use crate::schema_validation::work::tests::sources as context_sources;
    use crate::schema_validation::work::{
        self, ContextSources, INPUT, JSON_SIZE, NATIVE, ScalarSourceDisposition, SchemaInputError,
        SchemaInputStats, measure_schema_input,
    };
    use auctioneer_runtime::serialized_json_bytes;
    use quote::ToTokens as _;
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use std::collections::BTreeSet;
    use std::str::from_utf8;

    fn required_sources() -> BTreeSet<SourceUnit> {
        BTreeSet::from([SourceUnit::Native, SourceUnit::Input, SourceUnit::JsonSize])
    }

    fn before(data: &ScalarData) {
        assert!(data.roots.workspace.is_absolute());
        assert_eq!(data.sources.len(), 3);
        assert_eq!(
            data.sources
                .iter()
                .map(|source| source.unit)
                .collect::<BTreeSet<_>>(),
            required_sources()
        );
        for (unit, relative) in SOURCES {
            let source = row(data, unit);
            assert_eq!(source.path, data.roots.workspace.join(relative));
            assert_eq!(source.before, source.after);
            assert_eq!(source.sha256, digest(&source.before));
            assert!(!syntax(&source.before).items.is_empty());
        }
        assert_eq!(row(data, SourceUnit::Native).before, NATIVE);
        assert_eq!(row(data, SourceUnit::Input).before, INPUT);
        assert_eq!(row(data, SourceUnit::JsonSize).before, JSON_SIZE);
    }

    fn expected(raw_upper: u64) -> ScalarContract {
        ScalarContract {
            raw_utf8_with_quotes_upper: raw_upper,
            writes_per_nonempty_request_upper: 1,
            writes_per_empty_request_upper: 0,
            interrupted_retries_upper: 0,
            required_sources: required_sources(),
            unresolved: vec![
                "S1/S2 actual dependency identity/features/call-profile join",
                "S1/S2 serializer/formatter work and writer-invocation effects",
                "std Write provided-method request protocol binding",
                "caller-owned map height/navigation",
                "ordinary error/unwind cleanup",
                "whole-operation dependency stack facts",
            ],
            dependency_premise_binding: None,
        }
    }

    fn pending(contract: &ScalarContract) {
        assert_eq!(contract.required_sources, required_sources());
        assert_eq!(contract.dependency_premise_binding, None);
        assert_eq!(
            contract.unresolved,
            [
                "S1/S2 actual dependency identity/features/call-profile join",
                "S1/S2 serializer/formatter work and writer-invocation effects",
                "std Write provided-method request protocol binding",
                "caller-owned map height/navigation",
                "ordinary error/unwind cleanup",
                "whole-operation dependency stack facts",
            ]
        );
    }

    fn refuse_shape(data: &ScalarData, limits: SchemaInputLimits, unit: SourceUnit) {
        for attempts in [1_u64, 0_u64] {
            assert_eq!(
                derive_scalar_sources(data, limits, attempts),
                Err(Refusal::SourceShape(unit))
            );
        }
    }

    #[test]
    fn scalar_disposition_refusals_are_exercised_at_their_guards() {
        let call = |function: &str| OriginalCall {
            function: function.to_owned(),
            ordinal: 0,
            expression: "serialized_json_bytes(value)".to_owned(),
            callee: "serialized_json_bytes".to_owned(),
            receiver: None,
            arguments: vec!["value".to_owned()],
        };
        let text_owner = "Input::InputMeasurement::charge_string";
        let scalar_owner = "Input::InputMeasurement::visit";
        let outcomes = [
            (
                "function/owner mismatch",
                BTreeMap::from([(text_owner.to_owned(), vec![call(scalar_owner)])]),
                true,
            ),
            (
                "unexpected owner",
                BTreeMap::from([("Fake::unrelated".to_owned(), vec![call("Fake::unrelated")])]),
                true,
            ),
            (
                "duplicate owner call",
                BTreeMap::from([(
                    text_owner.to_owned(),
                    vec![call(text_owner), call(text_owner)],
                )]),
                true,
            ),
            (
                "missing scalar call",
                BTreeMap::from([(text_owner.to_owned(), vec![call(text_owner)])]),
                false,
            ),
        ];
        assert_eq!(outcomes.len(), 4);
        assert!(outcomes.iter().all(|(name, calls, is_shape_refusal)| {
            let refused_at_expected_guard =
                match (scalar_source_dispositions(calls), *is_shape_refusal) {
                    (Err(Refusal::SourceShape(SourceUnit::Input)), true)
                    | (Err(Refusal::MissingSourceProof), false) => true,
                    _ => false,
                };
            !name.is_empty() && refused_at_expected_guard
        }));
    }

    fn assert_string_source_mutations(data: &ScalarData, limits: SchemaInputLimits) {
        let unprechecked = changed(data, SourceUnit::Input, |file| {
            let body =
                implementation_body(file, &syn::parse_quote!(InputMeasurement), "charge_string");
            let original: syn::Stmt = syn::parse_quote!(self.check_string_len(text.len())?;);
            assert_eq!(
                body.stmts[0].to_token_stream().to_string(),
                original.to_token_stream().to_string()
            );
            body.stmts.remove(0);
        });
        refuse_shape(&unprechecked, limits, SourceUnit::Input);
        let redirected = changed(data, SourceUnit::Input, |file| {
            let body =
                implementation_body(file, &syn::parse_quote!(InputMeasurement), "charge_string");
            let original: syn::Stmt = syn::parse_quote! {
                let bytes = serialized_json_bytes(text)
                    .map_err(|_serialization| SchemaInputError::Representation)?;
            };
            assert_eq!(
                body.stmts[1].to_token_stream().to_string(),
                original.to_token_stream().to_string()
            );
            body.stmts[1] = syn::parse_quote! {
                let bytes = serialized_json_bytes(&Value::Null)
                    .map_err(|_serialization| SchemaInputError::Representation)?;
            };
        });
        refuse_shape(&redirected, limits, SourceUnit::Input);
    }

    fn assert_string_witnesses(limits: SchemaInputLimits) {
        let raw = "a".repeat(0xFFFF);
        assert_eq!(raw.len(), 0xFFFF);
        assert_eq!(
            measure_schema_input(&Value::String(raw), limits),
            Err(SchemaInputError::Bytes)
        );
        let ascii = "a".repeat(0xFFFE);
        assert_eq!(serialized_json_bytes(ascii.as_str()).unwrap(), 0x0001_0000);
        let nul = "\0".repeat(0xFFFE);
        assert_eq!(nul.len(), 0xFFFE);
        assert_eq!(serialized_json_bytes(nul.as_str()).unwrap(), 393_206);
        // Literal output witnesses are not a source-derived formatter bound.
        assert_eq!(
            measure_schema_input(&Value::String(nul), limits),
            Err(SchemaInputError::Bytes)
        );
        let mixed = json!({"\u{00e9}\"\n":"\u{1f642}\\\t\u{0000}"});
        assert_eq!(
            measure_schema_input(&mixed, limits),
            Ok(SchemaInputStats {
                serialized_bytes: 27,
                nodes: 3,
                max_depth: 1,
            })
        );
        for (text, literal) in [("", 2_u64), ("a", 3), ("\"", 4), ("\0", 8), ("\u{00e9}", 4)] {
            assert_eq!(serialized_json_bytes(text).unwrap(), literal);
        }
    }

    #[test]
    fn string_framing_bounds_rejected_prefixes() {
        let (data, limits) = fixture();
        before(&data);
        let result = derive_scalar_sources(&data, limits, 3);
        assert_eq!(result, Ok(expected(196_608)));
        let contract = result.unwrap();
        assert_eq!(contract.raw_utf8_with_quotes_upper, 196_608);
        pending(&contract);
        assert_eq!(
            derive_scalar_sources(&data, limits, 1),
            Ok(expected(0x0001_0000))
        );
        assert_eq!(derive_scalar_sources(&data, limits, 0), Ok(expected(0)));
        for unit in required_sources() {
            let equivalent = changed(&data, unit, |_| {});
            assert_eq!(
                syntax(&row(&equivalent, unit).before)
                    .to_token_stream()
                    .to_string(),
                syntax(&row(&data, unit).before)
                    .to_token_stream()
                    .to_string()
            );
            for (attempts, literal) in [(0, 0), (1, 0x0001_0000)] {
                assert_eq!(
                    derive_scalar_sources(&equivalent, limits, attempts),
                    Ok(expected(literal))
                );
            }
        }
        assert_string_witnesses(limits);
        assert_string_source_mutations(&data, limits);
        assert_eq!(
            derive_scalar_sources(&data, limits, u64::MAX),
            Err(Refusal::Overflow)
        );
        assert_current_source_registry_join();
    }

    type Protocol = (u64, u64, u64, u64);
    type ProtocolOutcome = (&'static str, Result<Protocol, Refusal>);
    type SourceControl<'a> = (
        &'static str,
        &'a [u8],
        &'static str,
        &'static str,
        SourceUnit,
    );

    fn scalar_protocol(profile: &ScalarContract) -> Protocol {
        (
            profile.raw_utf8_with_quotes_upper(),
            profile.writes_per_nonempty_request_upper(),
            profile.writes_per_empty_request_upper(),
            profile.interrupted_retries_upper(),
        )
    }

    fn scalar_source_controls<'a>(sources: &ContextSources<'a>) -> [SourceControl<'a>; 3] {
        [
            (
                "string precheck",
                sources.input,
                "self.check_string_len(text.len())?;",
                "",
                SourceUnit::Input,
            ),
            (
                "scalar dispatch",
                sources.input,
                "serialized_json_bytes(value)",
                "serialized_json_bytes(&Value::Null)",
                SourceUnit::Input,
            ),
            (
                "Counter writer",
                sources.json_size,
                "Ok(buf.len())",
                "Ok(0)",
                SourceUnit::JsonSize,
            ),
        ]
    }

    fn current_source_registry_controls(attempts: u64) -> Vec<ProtocolOutcome> {
        let sources = context_sources();
        let registry = registry_fixture();
        let engine = engine_fixture();
        let features = engine_features_fixture();
        assert_eq!(
            premises::validate_dependencies(&registry, &engine, &features),
            Ok(Qualification::Unqualified),
        );
        let mut outcomes = vec![(
            "original",
            derive_current_sources(&sources, &registry, &engine, &features, attempts)
                .map(|profile| scalar_protocol(&profile)),
        )];
        for (name, bytes, before, after, unit) in scalar_source_controls(&sources) {
            let original = from_utf8(bytes).unwrap();
            assert_eq!(original.matches(before).count(), 1, "unique source: {name}");
            let changed = original.replacen(before, after, 1).into_bytes();
            assert_ne!(changed, bytes);
            let supplied = ContextSources {
                input: if unit == SourceUnit::Input {
                    &changed
                } else {
                    sources.input
                },
                json_size: if unit == SourceUnit::JsonSize {
                    &changed
                } else {
                    sources.json_size
                },
                ..sources
            };
            outcomes.push((
                name,
                derive_current_sources(&supplied, &registry, &engine, &features, attempts)
                    .map(|profile| scalar_protocol(&profile)),
            ));
        }
        for mutation in ["registry version", "registry features"] {
            let mut changed = registry_fixture();
            let package = changed.packages.get_mut("serde_json").unwrap();
            if mutation == "registry version" {
                package.version.push('0');
            } else {
                assert!(
                    package
                        .features
                        .insert("fake_unreviewed_feature".to_owned())
                );
            }
            assert_ne!(changed.packages, registry.packages);
            outcomes.push((
                mutation,
                derive_current_sources(&sources, &changed, &engine, &features, attempts)
                    .map(|profile| scalar_protocol(&profile)),
            ));
        }
        outcomes
    }

    fn assert_current_source_registry_join() {
        let mut outcomes = Vec::new();
        for attempts in [0_u64, 1] {
            outcomes.extend(
                current_source_registry_controls(attempts)
                    .into_iter()
                    .map(|(name, result)| (attempts, name, result)),
            );
        }
        assert_eq!(
            outcomes,
            [
                (0, "original", Ok((0, 1, 0, 0))),
                (
                    0,
                    "string precheck",
                    Err(Refusal::SourceShape(SourceUnit::Input))
                ),
                (
                    0,
                    "scalar dispatch",
                    Err(Refusal::SourceShape(SourceUnit::Input))
                ),
                (
                    0,
                    "Counter writer",
                    Err(Refusal::SourceShape(SourceUnit::JsonSize))
                ),
                (
                    0,
                    "registry version",
                    Err(Refusal::DependencyProfile(PremiseRefusal::Identity))
                ),
                (
                    0,
                    "registry features",
                    Err(Refusal::DependencyProfile(PremiseRefusal::Features))
                ),
                (1, "original", Ok((0x0001_0000, 1, 0, 0))),
                (
                    1,
                    "string precheck",
                    Err(Refusal::SourceShape(SourceUnit::Input))
                ),
                (
                    1,
                    "scalar dispatch",
                    Err(Refusal::SourceShape(SourceUnit::Input))
                ),
                (
                    1,
                    "Counter writer",
                    Err(Refusal::SourceShape(SourceUnit::JsonSize))
                ),
                (
                    1,
                    "registry version",
                    Err(Refusal::DependencyProfile(PremiseRefusal::Identity))
                ),
                (
                    1,
                    "registry features",
                    Err(Refusal::DependencyProfile(PremiseRefusal::Features))
                ),
            ],
            "current scalar source and registry checks cannot be bypassed at zero attempts",
        );
    }

    fn assert_writer_source_mutations(data: &ScalarData, limits: SchemaInputLimits) {
        let short = changed(data, SourceUnit::JsonSize, |file| {
            let body = implementation_body(file, &syn::parse_quote!(Counter), "write");
            let tail = body.stmts.last_mut().unwrap();
            let original = syn::Stmt::Expr(syn::parse_quote!(Ok(buf.len())), None);
            assert_eq!(
                tail.to_token_stream().to_string(),
                original.to_token_stream().to_string()
            );
            *tail = syn::Stmt::Expr(syn::parse_quote!(Ok(buf.len().saturating_sub(1))), None);
        });
        refuse_shape(&short, limits, SourceUnit::JsonSize);
        let pretty = changed(data, SourceUnit::JsonSize, |file| {
            let mut hits = 0_usize;
            for item in &mut file.items {
                if let syn::Item::Fn(function) = item
                    && function.sig.ident == "serialized_json_bytes"
                {
                    let original: syn::Stmt =
                        syn::parse_quote!(serde_json::to_writer(&mut counter, value)?;);
                    assert_eq!(
                        function.block.stmts[1].to_token_stream().to_string(),
                        original.to_token_stream().to_string()
                    );
                    function.block.stmts[1] =
                        syn::parse_quote!(serde_json::to_writer_pretty(&mut counter, value)?;);
                    hits = hits.checked_add(1).unwrap();
                }
            }
            assert_eq!(hits, 1);
        });
        refuse_shape(&pretty, limits, SourceUnit::JsonSize);
    }

    fn expected_source_dispositions() -> Vec<ScalarSourceDisposition> {
        vec![
            ScalarSourceDisposition::PrecheckedStringOrKey(OriginalCall {
                function: "Input::InputMeasurement::charge_string".to_owned(),
                ordinal: 3,
                expression: "serialized_json_bytes (text)".to_owned(),
                callee: "serialized_json_bytes".to_owned(),
                receiver: None,
                arguments: vec!["text".to_owned()],
            }),
            ScalarSourceDisposition::NullBoolNumber(OriginalCall {
                function: "Input::InputMeasurement::visit".to_owned(),
                ordinal: 14,
                expression: "serialized_json_bytes (value)".to_owned(),
                callee: "serialized_json_bytes".to_owned(),
                receiver: None,
                arguments: vec!["value".to_owned()],
            }),
        ]
    }

    fn current_source_dispositions(
        sources: &ContextSources<'_>,
        attempts: u64,
    ) -> Result<Vec<ScalarSourceDisposition>, Refusal> {
        derive_current_sources(
            sources,
            &registry_fixture(),
            &engine_fixture(),
            &engine_features_fixture(),
            attempts,
        )?;
        let matched = work::context::checked_definitions(sources)
            .map_err(|error| super::source_error(&error))?;
        scalar_source_dispositions(&matched.calls)
    }

    fn assert_current_source_dispositions() {
        let sources = context_sources();
        let controls = scalar_source_controls(&sources).into_iter().chain([
            (
                "key forwarding",
                sources.input,
                "self.charge_string(key)?;",
                "self.charge_string(\"\")?;",
                SourceUnit::Input,
            ),
            (
                "string forwarding",
                sources.input,
                "Value::String(text) => self.charge_string(text),",
                "Value::String(_) => self.charge_string(\"\"),",
                SourceUnit::Input,
            ),
            (
                "container dispatch",
                sources.input,
                "Value::Null | Value::Bool(_) | Value::Number(_) => {",
                "Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_) => {",
                SourceUnit::Input,
            ),
            (
                "compact formatter",
                sources.json_size,
                "serde_json::to_writer(&mut counter, value)?;",
                "serde_json::to_writer_pretty(&mut counter, value)?;",
                SourceUnit::JsonSize,
            ),
        ]);
        let mut outcomes = Vec::new();
        let mut expected = Vec::new();
        for (name, bytes, before, after, unit) in controls {
            let original = from_utf8(bytes).unwrap();
            assert_eq!(original.matches(before).count(), 1, "unique source: {name}");
            let altered = original.replacen(before, after, 1).into_bytes();
            assert_ne!(altered, bytes);
            let mut supplied = sources;
            if unit == SourceUnit::Input {
                supplied.input = &altered;
            } else {
                assert_eq!(unit, SourceUnit::JsonSize);
                supplied.json_size = &altered;
            }
            let mut restored = supplied;
            restored.input = sources.input;
            restored.json_size = sources.json_size;
            assert_eq!(restored, sources);
            for attempts in [0_u64, 1] {
                for (stage, window, oracle) in [
                    ("before", sources, Ok(expected_source_dispositions())),
                    ("changed", supplied, Err(Refusal::SourceShape(unit))),
                    ("restored", restored, Ok(expected_source_dispositions())),
                ] {
                    outcomes.push((
                        attempts,
                        name,
                        stage,
                        current_source_dispositions(&window, attempts),
                    ));
                    expected.push((attempts, name, stage, oracle));
                }
            }
        }
        assert_eq!(
            outcomes.len(),
            42,
            "seven controls at zero/one attempts, each before/changed/restored",
        );
        assert_eq!(
            outcomes, expected,
            "actual scalar applicability must retain original sites at zero/one attempts",
        );
    }

    fn assert_scalar_dispatch_source_mutation(data: &ScalarData, limits: SchemaInputLimits) {
        let container = changed(data, SourceUnit::Input, |file| {
            let body = implementation_body(file, &syn::parse_quote!(InputMeasurement), "visit");
            let syn::Stmt::Expr(syn::Expr::Match(dispatch), None) = &mut body.stmts[1] else {
                panic!("own Value dispatch");
            };
            let original: syn::Pat = syn::parse_quote! {
                Value::Null | Value::Bool(_) | Value::Number(_)
            };
            let mut hits = 0_usize;
            for arm in &mut dispatch.arms {
                if arm.pat.to_token_stream().to_string() == original.to_token_stream().to_string() {
                    arm.pat = syn::parse_quote! {
                        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Array(_)
                    };
                    hits = hits.checked_add(1).unwrap();
                }
            }
            assert_eq!(hits, 1);
        });
        refuse_shape(&container, limits, SourceUnit::Input);
    }

    #[test]
    fn concrete_counter_protocol_requires_scalar_dispatch() {
        let (data, limits) = fixture();
        before(&data);
        let result = derive_scalar_sources(&data, limits, 1);
        assert_eq!(result, Ok(expected(0x0001_0000)));
        let contract = result.unwrap();
        assert_eq!(contract.writes_per_nonempty_request_upper, 1);
        assert_eq!(contract.writes_per_empty_request_upper, 0);
        assert_eq!(contract.interrupted_retries_upper, 0);
        pending(&contract);
        // Conditional per-request facts do not discharge S1/S2 at zero calls.
        let zero = derive_scalar_sources(&data, limits, 0);
        assert_eq!(zero, Ok(expected(0)));
        pending(&zero.unwrap());
        assert_writer_source_mutations(&data, limits);
        assert_string_source_mutations(&data, limits);
        assert_scalar_dispatch_source_mutation(&data, limits);
        assert_current_source_dispositions();
    }

    fn assert_missing_duplicate_and_changed(data: &ScalarData, limits: SchemaInputLimits) {
        for unit in required_sources() {
            let missing = super::fixture::without_source(data, unit);
            let duplicate = super::fixture::duplicate_source(data, unit);
            let mut drift = data.clone();
            let changed_source = drift
                .sources
                .iter_mut()
                .find(|source| source.unit == unit)
                .unwrap();
            changed_source.after.push(b'\n');
            assert_ne!(changed_source.before, changed_source.after);
            let retargeted = super::fixture::wrong_path(data, unit);
            let wrong_digest = super::fixture::wrong_digest(data, unit);
            for attempts in [1_u64, 0_u64] {
                assert_eq!(
                    derive_scalar_sources(&missing, limits, attempts),
                    Err(Refusal::MissingSource(unit))
                );
                assert_eq!(
                    derive_scalar_sources(&duplicate, limits, attempts),
                    Err(Refusal::DuplicateSource(unit))
                );
                assert_eq!(
                    derive_scalar_sources(&drift, limits, attempts),
                    Err(Refusal::SourceChanged(unit))
                );
                assert_eq!(
                    derive_scalar_sources(&retargeted, limits, attempts),
                    Err(Refusal::SourcePath(unit))
                );
                assert_eq!(
                    derive_scalar_sources(&wrong_digest, limits, attempts),
                    Err(Refusal::SourceChanged(unit))
                );
            }
            let active_attribute = changed(data, unit, |file| {
                let attribute: syn::Attribute =
                    syn::parse_quote!(#![fake_unapproved_scalar_attribute]);
                file.attrs.push(attribute);
            });
            refuse_shape(&active_attribute, limits, unit);
        }
    }

    #[test]
    fn missing_and_rehashed_scalar_sources_refuse_at_zero_attempts() {
        let (data, limits) = fixture();
        before(&data);
        let zero = derive_scalar_sources(&data, limits, 0);
        assert_eq!(zero, Ok(expected(0)));
        pending(&zero.unwrap());
        assert_missing_duplicate_and_changed(&data, limits);
    }
}
