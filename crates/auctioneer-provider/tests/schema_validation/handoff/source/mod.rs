//! Current-source consumption window, not semantic/cost authority.
//!
//! The sealed seed/view supply the expected compiler identity. Probe results,
//! paths, bytes and digests are data, not permission to approve changed bodies.
//! Only owner-declared Auctioneer context/caller paths belong to this roster.
//! Supplied-facts collectors and checked bytes are not authority producers.
//! This window does not discharge builtin resolution, helper recipes, resource
//! bounds, target facts, cleanup or qualification. No serving API is introduced.

use crate::schema_build::application::CapturedSeed;
use crate::schema_build::selected::probe_compiler;
use crate::schema_residency::descriptor::ValidationView;
use crate::schema_residency::read_regular;
use crate::schema_validation::type_support::{self, TypeSourceUnit};
use crate::schema_validation::work::{self, CallerSourceUnit, SourceRole};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::path::{Path, PathBuf};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceUnit {
    Context(SourceRole),
    Caller(CallerSourceUnit),
    TypeSupport(TypeSourceUnit),
}

#[derive(Clone, Copy)]
struct SourceSpec {
    unit: SourceUnit,
    relative: &'static str,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct CompilerData {
    executable: PathBuf,
    verbose: String,
}

fn source_roster() -> impl Iterator<Item = SourceSpec> {
    let contexts = work::context_source_paths()
        .iter()
        .map(|&(role, relative)| SourceSpec {
            unit: SourceUnit::Context(role),
            relative,
        });
    let callers = work::caller_source_paths()
        .iter()
        .map(|&(unit, relative)| SourceSpec {
            unit: SourceUnit::Caller(unit),
            relative,
        });
    let support = type_support::source_paths()
        .iter()
        .map(|&(unit, relative)| SourceSpec {
            unit: SourceUnit::TypeSupport(unit),
            relative,
        });
    contexts.chain(callers).chain(support)
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct SourceData {
    // Untrusted labels deliberately allow unknown/extra records in controls.
    unit: String,
    path: PathBuf,
    // Sharing is limited to immutable fixture data; live reads still reread
    // the filesystem in both phases and equality compares byte contents.
    bytes: Rc<[u8]>,
    sha256: String,
}

pub(in crate::schema_validation) struct SourceInputs<'a> {
    compiler: &'a CompilerData,
    sources: &'a [SourceData],
}

enum SelectionError {
    Missing,
    Duplicate,
}

type RecordData<'a, P> = (&'a P, &'a [u8], &'a [u8], &'a str);

fn select_record<U: PartialEq, T>(
    records: impl Iterator<Item = (U, T)>,
    unit: &U,
) -> Result<T, SelectionError> {
    let mut matching = records.filter(|(candidate, _record)| candidate == unit);
    let (_, record) = matching.next().ok_or(SelectionError::Missing)?;
    if matching.next().is_some() {
        return Err(SelectionError::Duplicate);
    }
    Ok(record)
}

fn path_matches<P: PartialEq + ?Sized>(actual: &P, expected: Option<&P>) -> bool {
    expected == Some(actual)
}

fn record_unchanged(before: &[u8], after: &[u8], sha256: &str) -> bool {
    before == after && sha256 == source_digest(before)
}

// Borrowed consumed DATA only. There is no constructor, mutable access or
// filesystem selection here; the existing window owns its fixed roster.
impl SourceInputs<'_> {
    // Conditional borrowed DATA, never a SourceInputs constructor or approval.
    // Owner-supplied errors retain missing/duplicate/path/changed precedence.
    // Path equality stays owner-specific (Path or literal str); None refuses
    // a non-absolute expected path only after missing/duplicate selection.
    pub(in crate::schema_validation) fn checked_record_data<
        'a,
        U: PartialEq,
        P: PartialEq + ?Sized + 'a,
        E,
    >(
        records: impl Iterator<Item = (U, RecordData<'a, P>)>,
        unit: &U,
        expected_path: Option<&P>,
        (missing, duplicate, path, changed): (E, E, E, E),
    ) -> Result<(&'a P, &'a [u8], &'a str), E> {
        let (actual, before, after, sha256) =
            select_record(records, unit).map_err(|error| match error {
                SelectionError::Missing => missing,
                SelectionError::Duplicate => duplicate,
            })?;
        if !path_matches(actual, expected_path) {
            return Err(path);
        }
        if !record_unchanged(before, after, sha256) {
            return Err(changed);
        }
        Ok((actual, before, sha256))
    }

    pub(in crate::schema_validation) fn compiler(&self) -> (&Path, &str) {
        (&self.compiler.executable, &self.compiler.verbose)
    }

    pub(in crate::schema_validation) fn source_count(&self) -> usize {
        self.sources.len()
    }

    // Borrow checked DATA by an owning roster path, never a proof label or I/O.
    pub(in crate::schema_validation) fn source_record(
        &self,
        relative: &str,
    ) -> Option<(&Path, &[u8], &str)> {
        let expected =
            select_record(source_roster().map(|spec| (spec.relative, spec)), &relative).ok()?;
        let record = source_row(self.sources, expected.unit)?;
        Some((
            record.path.as_path(),
            record.bytes.as_ref(),
            record.sha256.as_str(),
        ))
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase {
    Before,
    After,
}

// Private data seam only. It cannot replace a seed/view/runtime check, choose
// expected identity, construct a descriptor or seal an analysis result.
trait SourceReads {
    fn compiler(&mut self, phase: Phase) -> Result<CompilerData, ()>;
    fn sources(&mut self, phase: Phase) -> Result<Vec<SourceData>, SourceUnit>;
}

#[derive(Debug, Eq, PartialEq)]
pub(in crate::schema_validation) enum SourceError<E> {
    Binding,
    CompilerBinding,
    SourceCoverage,
    SourcePath(SourceUnit),
    SourceRead(SourceUnit),
    SourceChanged(SourceUnit),
    Interpretation(E),
}

fn binding_is_current(seed: &CapturedSeed, view: ValidationView<'_>) -> bool {
    let seed_check = super::check_seed(seed, view);
    let runtime_check = view.recheck();
    seed_check.is_ok() && runtime_check.is_ok()
}

fn expected_compiler(seed: &CapturedSeed) -> Result<CompilerData, ()> {
    let manifest: Value = serde_json::from_slice(&seed.manifest_bytes).map_err(|_error| ())?;
    let executable = manifest
        .pointer("/build_environment/RUSTC")
        .and_then(Value::as_str)
        .filter(|path| !path.is_empty())
        .ok_or(())?;
    let verbose = manifest
        .pointer("/build/compiler_verbose")
        .and_then(Value::as_str)
        .filter(|version| !version.is_empty())
        .ok_or(())?;
    if !Path::new(executable).is_absolute() {
        return Err(());
    }
    Ok(CompilerData {
        executable: executable.into(),
        verbose: verbose.to_owned(),
    })
}

fn source_paths() -> Result<Vec<PathBuf>, ()> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or(())?;
    Ok(source_roster()
        .map(|spec| workspace.join(spec.relative))
        .collect())
}

fn source_digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

struct CurrentSources {
    paths: Vec<PathBuf>,
}

impl SourceReads for CurrentSources {
    fn compiler(&mut self, _phase: Phase) -> Result<CompilerData, ()> {
        probe_compiler()
            .map(|(executable, verbose)| CompilerData {
                executable,
                verbose,
            })
            .map_err(|_error| ())
    }

    fn sources(&mut self, _phase: Phase) -> Result<Vec<SourceData>, SourceUnit> {
        let mut sources = Vec::with_capacity(self.paths.len());
        let mut first_error = None;
        for (spec, path) in source_roster().zip(&self.paths) {
            match read_regular(path) {
                Ok(bytes) => sources.push(SourceData {
                    unit: format!("{:?}", spec.unit),
                    path: path.clone(),
                    sha256: source_digest(&bytes),
                    bytes: bytes.into(),
                }),
                Err(_error) => {
                    if first_error.is_none() {
                        first_error = Some(spec.unit);
                    }
                }
            }
        }
        match first_error {
            Some(unit) => Err(unit),
            None => Ok(sources),
        }
    }
}

fn source_row(sources: &[SourceData], unit: SourceUnit) -> Option<&SourceData> {
    let name = format!("{unit:?}");
    select_record(
        sources.iter().map(|source| (source.unit.as_str(), source)),
        &name.as_str(),
    )
    .ok()
}

fn checked_sources<'a, E>(
    records: &'a Result<Vec<SourceData>, SourceUnit>,
    paths: &[PathBuf],
) -> Result<&'a [SourceData], SourceError<E>> {
    let sources = records
        .as_ref()
        .map_err(|unit| SourceError::SourceRead(*unit))?;
    let expected_count = source_roster().count();
    if sources.len() != expected_count
        || paths.len() != expected_count
        || source_roster().any(|spec| source_row(sources, spec.unit).is_none())
    {
        return Err(SourceError::SourceCoverage);
    }
    for (spec, path) in source_roster().zip(paths) {
        let source = source_row(sources, spec.unit).ok_or(SourceError::SourceCoverage)?;
        if !path_matches(source.path.as_path(), Some(path.as_path())) {
            return Err(SourceError::SourcePath(spec.unit));
        }
    }
    for spec in source_roster() {
        let source = source_row(sources, spec.unit).ok_or(SourceError::SourceCoverage)?;
        if !record_unchanged(&source.bytes, &source.bytes, &source.sha256) {
            return Err(SourceError::SourceChanged(spec.unit));
        }
    }
    Ok(sources)
}

// The facade only supplies real I/O to the same kernel as the private data seam.
pub(in crate::schema_validation) fn with_current_sources<T, E>(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    interpret: impl FnOnce(&SourceInputs<'_>) -> Result<T, E>,
) -> Result<T, SourceError<E>> {
    // Bind before deriving paths; the kernel rechecks at the actual opening.
    if !binding_is_current(seed, view) {
        return Err(SourceError::Binding);
    }
    expected_compiler(seed).map_err(|()| SourceError::CompilerBinding)?;
    let paths = source_paths().map_err(|()| SourceError::CompilerBinding)?;
    with_source_data(
        seed,
        view,
        &mut CurrentSources { paths },
        |_phase| {},
        interpret,
    )
}

// The observer reports completed real seed/view/runtime checks; it supplies no
// approval or replacement recheck result. Returned interpretation errors must
// still close the window. Integrity refusals take precedence over that error.
fn with_source_data<T, E>(
    seed: &CapturedSeed,
    view: ValidationView<'_>,
    reads: &mut impl SourceReads,
    mut observe_check: impl FnMut(Phase),
    interpret: impl FnOnce(&SourceInputs<'_>) -> Result<T, E>,
) -> Result<T, SourceError<E>> {
    let opening_binding = binding_is_current(seed, view);
    observe_check(Phase::Before);
    if !opening_binding {
        return Err(SourceError::Binding);
    }
    let expected = expected_compiler(seed).map_err(|()| SourceError::CompilerBinding)?;
    let paths = source_paths().map_err(|()| SourceError::CompilerBinding)?;
    let compiler_before = reads.compiler(Phase::Before);
    let sources_before = reads.sources(Phase::Before);
    let before_check = checked_sources(&sources_before, &paths);
    let provisional = if compiler_before.as_ref() == Ok(&expected) {
        before_check.map(|sources| {
            interpret(&SourceInputs {
                compiler: &expected,
                sources,
            })
        })
    } else {
        Err(SourceError::CompilerBinding)
    };

    // No returned read/probe/consumer error may skip another closing check.
    let sources_after = reads.sources(Phase::After);
    let after_check = checked_sources(&sources_after, &paths);
    let compiler_after = reads.compiler(Phase::After);
    let closing_binding = binding_is_current(seed, view);
    observe_check(Phase::After);

    // Local priority: binding, either compiler, Before/After source refusals,
    // then consumer refusal. This ordering grants no semantic/cost authority.
    if !closing_binding {
        return Err(SourceError::Binding);
    }
    if compiler_before.as_ref() != Ok(&expected) || compiler_after.as_ref() != Ok(&expected) {
        return Err(SourceError::CompilerBinding);
    }
    let interpreted = provisional?;
    let after = after_check?;
    let before = sources_before
        .as_ref()
        .map_err(|unit| SourceError::SourceRead(*unit))?;
    for spec in source_roster() {
        let prior = source_row(before, spec.unit).ok_or(SourceError::SourceCoverage)?;
        let current = source_row(after, spec.unit).ok_or(SourceError::SourceCoverage)?;
        if prior != current {
            return Err(SourceError::SourceChanged(spec.unit));
        }
    }
    interpreted.map_err(SourceError::Interpretation)
}

#[cfg(test)]
mod tests {
    use super::{
        CompilerData, Phase, SourceData, SourceError, SourceInputs, SourceReads, SourceSpec,
        SourceUnit, TypeSourceUnit, source_roster, with_current_sources, with_source_data,
    };
    use crate::schema_build::{
        RegistryProjection, application::CapturedSeed, selected::probe_compiler,
    };
    use crate::schema_formats::HOSTNAME_SOURCE;
    use crate::schema_residency::{
        descriptor::ValidationView, read_regular, with_current_descriptor,
    };
    use crate::schema_selected_half_search::{HalfDirection, HalfSearchCertificate};
    use crate::schema_validation::operations::premises::{self, programs};
    use crate::schema_validation::operations::source_syntax::OriginalCall;
    use crate::schema_validation::work::{self, CallerSourceUnit, SourceRole};
    use crate::schema_validation::{handoff, type_support};
    use auctioneer_provider::schema::SchemaInputLimits;
    use serde_json::Value;
    use sha2::{Digest as _, Sha256};
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, Seek as _, Write as _};
    use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
    use std::{cell::RefCell, path::Path, rc::Rc};

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum ConsumerError {
        UnreviewedSource,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Event {
        Check(Phase),
        Compiler(Phase),
        Sources(Phase),
        Interpret,
    }

    #[derive(Clone)]
    struct Round {
        compiler: Result<CompilerData, ()>,
        sources: Result<Vec<SourceData>, SourceUnit>,
    }

    struct Replay {
        before: Round,
        after: Round,
        events: Rc<RefCell<Vec<Event>>>,
    }

    impl SourceReads for Replay {
        fn compiler(&mut self, phase: Phase) -> Result<CompilerData, ()> {
            self.events.borrow_mut().push(Event::Compiler(phase));
            match phase {
                Phase::Before => self.before.compiler.clone(),
                Phase::After => self.after.compiler.clone(),
            }
        }

        fn sources(&mut self, phase: Phase) -> Result<Vec<SourceData>, SourceUnit> {
            self.events.borrow_mut().push(Event::Sources(phase));
            match phase {
                Phase::Before => self.before.sources.clone(),
                Phase::After => self.after.sources.clone(),
            }
        }
    }

    struct Fixture {
        expected: CompilerData,
        observed: CompilerData,
        sources: Vec<SourceData>,
    }

    struct SnapshotRestore {
        file: File,
        original: Vec<u8>,
    }

    impl SnapshotRestore {
        fn restore(&mut self) -> io::Result<()> {
            self.file.rewind()?;
            self.file.write_all(&self.original)
        }
    }

    impl Drop for SnapshotRestore {
        fn drop(&mut self) {
            self.restore()
                .expect("restore disposable captured schema snapshot on scope exit");
        }
    }

    fn digest(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }

    fn fixture(seed: &CapturedSeed, view: ValidationView<'_>) -> Fixture {
        handoff::check_seed(seed, view).expect("actual accepted capture before source setup");
        view.recheck()
            .expect("actual runtime witness before source setup");
        let manifest: Value =
            serde_json::from_slice(&seed.manifest_bytes).expect("accepted manifest JSON");
        let expected = CompilerData {
            executable: manifest
                .pointer("/build_environment/RUSTC")
                .and_then(Value::as_str)
                .expect("captured compiler path")
                .into(),
            verbose: manifest
                .pointer("/build/compiler_verbose")
                .and_then(Value::as_str)
                .expect("captured compiler identity")
                .to_owned(),
        };
        let (executable, verbose) = probe_compiler().expect("existing bounded compiler probe");
        let observed = CompilerData {
            executable,
            verbose,
        };
        assert_eq!(
            (&observed.executable, &observed.verbose),
            (&expected.executable, &expected.verbose),
            "expected identity comes from the seed, not a probe clone"
        );
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("workspace parent");
        // Setup snapshots are data only, not a source-consumption window.
        let sources = source_roster()
            .map(|spec| {
                let path = workspace.join(spec.relative);
                let bytes = read_regular(&path).expect("existing bounded regular source reader");
                assert!(!bytes.is_empty());
                SourceData {
                    unit: format!("{:?}", spec.unit),
                    path,
                    sha256: digest(&bytes),
                    bytes: bytes.into(),
                }
            })
            .collect();
        Fixture {
            expected,
            observed,
            sources,
        }
    }

    fn replay(data: &Fixture) -> Replay {
        let round = Round {
            compiler: Ok(data.observed.clone()),
            sources: Ok(data.sources.clone()),
        };
        let mut reads = Replay {
            before: round.clone(),
            after: round,
            events: Rc::default(),
        };
        // Verify the supplied replay data before asking the stub to evaluate it.
        assert_eq!(reads.compiler(Phase::Before), Ok(data.expected.clone()));
        assert_eq!(reads.sources(Phase::Before), Ok(data.sources.clone()));
        reads.events.borrow_mut().clear();
        reads
    }

    fn append_byte(source: &mut SourceData, byte: u8) {
        let mut replacement = source.bytes.to_vec();
        replacement.push(byte);
        source.bytes = replacement.into();
    }

    #[test]
    fn replay_reuses_immutable_source_storage_without_caching_observations() {
        let observed = CompilerData {
            executable: Path::new("/fake-rustc").to_path_buf(),
            verbose: "fake compiler identity".to_owned(),
        };
        let bytes = b"fake source bytes".to_vec();
        let data = Fixture {
            expected: observed.clone(),
            observed,
            sources: vec![SourceData {
                unit: "fake-source".to_owned(),
                path: Path::new("/fake-source.rs").to_path_buf(),
                sha256: digest(&bytes),
                bytes: bytes.into(),
            }],
        };
        let mut first = replay(&data);
        let second = replay(&data);
        let original = data.sources.first().unwrap();
        for round in [&first.before, &first.after, &second.before, &second.after] {
            let source = round.sources.as_ref().unwrap().first().unwrap();
            assert_eq!(source, original);
            assert!(Rc::ptr_eq(&source.bytes, &original.bytes));
        }
        let returned_sources = first.sources(Phase::Before).unwrap();
        assert_eq!(returned_sources, data.sources);
        assert!(Rc::ptr_eq(
            &returned_sources.first().unwrap().bytes,
            &original.bytes
        ));
        assert_eq!(
            *first.events.borrow(),
            [Event::Sources(Phase::Before)],
            "a shared input still performs each requested read"
        );
        assert!(second.events.borrow().is_empty());
    }

    #[test]
    fn source_data_copy_on_write_detaches_only_the_changed_file() {
        let make_source = |unit: &str, bytes: &[u8]| SourceData {
            unit: unit.to_owned(),
            path: Path::new("/fake-source.rs").to_path_buf(),
            sha256: digest(bytes),
            bytes: bytes.into(),
        };
        let original = [
            make_source("fake-first", b"first source"),
            make_source("fake-second", b"second source"),
        ];
        let mut changed = original.clone();
        let [first, second] = &mut changed;
        let [original_first, original_second] = &original;
        assert!(Rc::ptr_eq(&first.bytes, &original_first.bytes));
        assert!(Rc::ptr_eq(&second.bytes, &original_second.bytes));
        append_byte(first, b'!');
        assert_eq!(first.bytes.as_ref(), b"first source!");
        assert_eq!(original_first.bytes.as_ref(), b"first source");
        assert!(!Rc::ptr_eq(&first.bytes, &original_first.bytes));
        assert!(Rc::ptr_eq(&second.bytes, &original_second.bytes));
        assert_eq!(*second, *original_second);
        assert_eq!(first.sha256, original_first.sha256);
        assert_ne!(first.sha256, digest(&first.bytes));
    }

    fn inspect_inputs(inputs: &SourceInputs<'_>, data: &Fixture) -> usize {
        assert_eq!(
            inputs.compiler(),
            (
                data.expected.executable.as_path(),
                data.expected.verbose.as_str()
            )
        );
        assert_eq!(inputs.sources, data.sources.as_slice());
        assert_eq!(inputs.source_count(), 67);
        for (source, spec) in inputs.sources.iter().zip(source_roster()) {
            assert_eq!(source.unit, format!("{:?}", spec.unit));
            assert!(source.path.is_absolute());
            assert!(source.path.ends_with(spec.relative));
            assert_eq!(source.sha256, digest(&source.bytes));
        }
        inputs.source_count()
    }

    fn run_data(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        data: &Fixture,
        reads: &mut Replay,
        fail: bool,
    ) -> Result<usize, SourceError<ConsumerError>> {
        let checks = Rc::clone(&reads.events);
        let interpretation = Rc::clone(&reads.events);
        with_source_data(
            seed,
            view,
            reads,
            |phase| checks.borrow_mut().push(Event::Check(phase)),
            |inputs| {
                interpretation.borrow_mut().push(Event::Interpret);
                let count = inspect_inputs(inputs, data);
                if fail {
                    Err(ConsumerError::UnreviewedSource)
                } else {
                    Ok(count)
                }
            },
        )
    }

    fn expected_events() -> Vec<Event> {
        vec![
            Event::Check(Phase::Before),
            Event::Compiler(Phase::Before),
            Event::Sources(Phase::Before),
            Event::Interpret,
            Event::Sources(Phase::After),
            Event::Compiler(Phase::After),
            Event::Check(Phase::After),
        ]
    }

    const INDEPENDENT_SOURCE_ROSTER: [(SourceUnit, &str); 27] = [
        (
            SourceUnit::Context(SourceRole::Native),
            "crates/auctioneer-provider/src/schema/native.rs",
        ),
        (
            SourceUnit::Context(SourceRole::Budget),
            "crates/auctioneer-provider/src/schema/mod.rs",
        ),
        (
            SourceUnit::Context(SourceRole::Input),
            "crates/auctioneer-provider/src/schema/input.rs",
        ),
        (
            SourceUnit::Context(SourceRole::JsonSize),
            "crates/auctioneer-runtime/src/json_size.rs",
        ),
        (
            SourceUnit::Context(SourceRole::JsonField),
            "crates/auctioneer-openrtb/src/types/field.rs",
        ),
        (
            SourceUnit::Context(SourceRole::ExchangeSchema),
            "crates/auctioneer-exchange/src/run/schema.rs",
        ),
        (
            SourceUnit::Context(SourceRole::ExchangeRun),
            "crates/auctioneer-exchange/src/run/mod.rs",
        ),
        (
            SourceUnit::Context(SourceRole::ExchangeSplit),
            "crates/auctioneer-exchange/src/split/mod.rs",
        ),
        (
            SourceUnit::Context(SourceRole::ExchangeLimits),
            "crates/auctioneer-exchange/src/limits.rs",
        ),
        (
            SourceUnit::Context(SourceRole::DispatchGenerator),
            "crates/auctioneer-config/src/schema_staging_build.rs",
        ),
        (
            SourceUnit::Context(SourceRole::Formats),
            "crates/auctioneer-provider/src/schema/staging.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::CorePrepare),
            "crates/auctioneer-core/src/auction/prepare.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::CoreServices),
            "crates/auctioneer-core/src/auction/services.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::CoreOperation),
            "crates/auctioneer-core/src/auction/operation.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::PolicyHost),
            "crates/auctioneer-core/src/config/policy_host.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::PolicyResolve),
            "crates/auctioneer-core/src/config/resolve.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::NormalizedPrepare),
            "crates/auctioneer-openrtb/src/prepare/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ImplicitFill),
            "crates/auctioneer-openrtb/src/prepare/implicit_fill.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeContext),
            "crates/auctioneer-exchange/src/context.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::RuntimeBudget),
            "crates/auctioneer-runtime/src/budget.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::CoreAuctionRoot),
            "crates/auctioneer-core/src/auction/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::CoreConfigRoot),
            "crates/auctioneer-core/src/config/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::OpenRtbRoot),
            "crates/auctioneer-openrtb/src/lib.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::RuntimeRoot),
            "crates/auctioneer-runtime/src/lib.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeRoot),
            "crates/auctioneer-exchange/src/lib.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::BidderTypes),
            "crates/auctioneer-provider/src/types.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::BidderRoot),
            "crates/auctioneer-provider/src/lib.rs",
        ),
    ];

    const INDEPENDENT_CALLER_SUPPORT_ROSTER: [(SourceUnit, &str); 5] = [
        (
            SourceUnit::Caller(CallerSourceUnit::PrivacyProjection),
            "crates/auctioneer-exchange/src/privacy_projection.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ScrubClassified),
            "crates/auctioneer-exchange/src/scrub/classified.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ScrubFields),
            "crates/auctioneer-exchange/src/scrub/fields.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ScrubRoot),
            "crates/auctioneer-exchange/src/scrub/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ScrubLimits),
            "crates/auctioneer-exchange/src/scrub/limits.rs",
        ),
    ];

    fn caller_support_unit(unit: SourceUnit) -> bool {
        INDEPENDENT_CALLER_SUPPORT_ROSTER
            .iter()
            .any(|row| row.0 == unit)
    }

    const INDEPENDENT_MODULE_SEAM_ROSTER: [(SourceUnit, &str); 20] = [
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeModules),
            "crates/auctioneer-exchange/src/run/modules.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneral),
            "crates/auctioneer-exchange/src/general/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralExecution),
            "crates/auctioneer-exchange/src/general/execution.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralBlocking),
            "crates/auctioneer-exchange/src/general/blocking.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralInstances),
            "crates/auctioneer-exchange/src/general/instances.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralView),
            "crates/auctioneer-exchange/src/general/view.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralRoot),
            "crates/auctioneer-exchange/src/general/root.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralImpression),
            "crates/auctioneer-exchange/src/general/impression.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeGeneralSelection),
            "crates/auctioneer-exchange/src/general/selection.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeEnrichment),
            "crates/auctioneer-exchange/src/enrichment/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeEnrichmentExecution),
            "crates/auctioneer-exchange/src/enrichment/execution.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeEnrichmentContextual),
            "crates/auctioneer-exchange/src/enrichment/contextual.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangeModuleTiming),
            "crates/auctioneer-exchange/src/module_timing.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderGeneral),
            "crates/auctioneer-provider/src/general/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderGeneralContract),
            "crates/auctioneer-provider/src/general_contract.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderGeneralMembership),
            "crates/auctioneer-provider/src/general_membership.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderEnrichment),
            "crates/auctioneer-provider/src/enrichment/mod.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderEnrichmentContract),
            "crates/auctioneer-provider/src/enrichment_contract.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderModuleResources),
            "crates/auctioneer-provider/src/module_resources.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderModuleApplicability),
            "crates/auctioneer-provider/src/module_applicability.rs",
        ),
    ];

    const INDEPENDENT_MODULE_PLAN_ROSTER: [(SourceUnit, &str); 2] = [
        (
            SourceUnit::Caller(CallerSourceUnit::ExchangePlan),
            "crates/auctioneer-exchange/src/plan.rs",
        ),
        (
            SourceUnit::Caller(CallerSourceUnit::ProviderGeneralPlan),
            "crates/auctioneer-provider/src/general_plan.rs",
        ),
    ];

    fn module_support_unit(unit: SourceUnit) -> bool {
        INDEPENDENT_MODULE_SEAM_ROSTER
            .iter()
            .chain(&INDEPENDENT_MODULE_PLAN_ROSTER)
            .any(|row| row.0 == unit)
    }

    const INDEPENDENT_TYPE_SUPPORT_ROSTER: [(SourceUnit, &str); 13] = [
        (
            SourceUnit::TypeSupport(TypeSourceUnit::RequestModels),
            "crates/auctioneer-openrtb/src/types/bid_request.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::DeviceModels),
            "crates/auctioneer-openrtb/src/types/device.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::InventoryModels),
            "crates/auctioneer-openrtb/src/types/inventory.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::UserModels),
            "crates/auctioneer-openrtb/src/types/user.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::RegsModels),
            "crates/auctioneer-openrtb/src/types/regs.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::SourceModels),
            "crates/auctioneer-openrtb/src/types/source.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::ImpExtensions),
            "crates/auctioneer-openrtb/src/ext/imp.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::MiscExtensions),
            "crates/auctioneer-openrtb/src/ext/misc.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::RequestExtensions),
            "crates/auctioneer-openrtb/src/ext/request_prebid.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::Normalized),
            "crates/auctioneer-openrtb/src/normalized.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::TypeModules),
            "crates/auctioneer-openrtb/src/types/mod.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::ExtensionModules),
            "crates/auctioneer-openrtb/src/ext/mod.rs",
        ),
        (
            SourceUnit::TypeSupport(TypeSourceUnit::ResponseTypes),
            "crates/auctioneer-exchange/src/response.rs",
        ),
    ];

    fn source_unit_label(unit: SourceUnit) -> String {
        format!("{unit:?}")
    }

    fn assert_roster() {
        let complete: Vec<_> = source_roster().collect();
        let core = complete
            .iter()
            .filter(|spec| {
                !matches!(spec.unit, SourceUnit::TypeSupport(_))
                    && !caller_support_unit(spec.unit)
                    && !module_support_unit(spec.unit)
            })
            .map(|spec| (spec.unit, spec.relative))
            .collect::<Vec<_>>();
        assert_eq!(core, INDEPENDENT_SOURCE_ROSTER);
        assert_eq!(core.len(), 27);
        let caller_support = complete
            .iter()
            .filter(|spec| caller_support_unit(spec.unit))
            .map(|spec| (spec.unit, spec.relative))
            .collect::<Vec<_>>();
        assert_eq!(caller_support, INDEPENDENT_CALLER_SUPPORT_ROSTER);
        assert_eq!(caller_support.len(), 5);
        assert_module_roster(&complete);
        let support = complete
            .iter()
            .filter(|spec| matches!(spec.unit, SourceUnit::TypeSupport(_)))
            .map(|spec| (spec.unit, spec.relative))
            .collect::<Vec<_>>();
        assert_eq!(
            support, INDEPENDENT_TYPE_SUPPORT_ROSTER,
            "the complete core must not hide missing type-support records"
        );
        assert_eq!(support.len(), 13);
        assert_eq!(
            complete
                .iter()
                .map(|spec| (spec.unit, spec.relative))
                .collect::<Vec<_>>(),
            INDEPENDENT_SOURCE_ROSTER
                .iter()
                .chain(&INDEPENDENT_CALLER_SUPPORT_ROSTER)
                .chain(&INDEPENDENT_MODULE_SEAM_ROSTER)
                .chain(&INDEPENDENT_MODULE_PLAN_ROSTER)
                .chain(&INDEPENDENT_TYPE_SUPPORT_ROSTER)
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            complete
                .iter()
                .filter(|spec| !module_support_unit(spec.unit))
                .count(),
            45
        );
        assert_eq!(complete.len(), 67);
        assert_eq!(
            complete
                .iter()
                .filter(|spec| matches!(spec.unit, SourceUnit::Context(_)))
                .count(),
            11
        );
        assert_eq!(
            complete
                .iter()
                .filter(|spec| matches!(spec.unit, SourceUnit::Caller(_))
                    && !caller_support_unit(spec.unit)
                    && !module_support_unit(spec.unit))
                .count(),
            16
        );
        let units: BTreeSet<_> = complete
            .iter()
            .map(|spec| format!("{:?}", spec.unit))
            .collect();
        let paths: BTreeSet<_> = complete.iter().map(|spec| spec.relative).collect();
        assert_eq!(units.len(), 67);
        assert_eq!(paths.len(), 67);
    }

    fn assert_module_roster(complete: &[SourceSpec]) {
        let module_support = complete
            .iter()
            .filter(|spec| module_support_unit(spec.unit))
            .map(|spec| (spec.unit, spec.relative))
            .collect::<Vec<_>>();
        assert_eq!(
            module_support,
            INDEPENDENT_MODULE_SEAM_ROSTER
                .iter()
                .chain(&INDEPENDENT_MODULE_PLAN_ROSTER)
                .copied()
                .collect::<Vec<_>>()
        );
        assert_eq!(INDEPENDENT_MODULE_SEAM_ROSTER.len(), 20);
        assert_eq!(INDEPENDENT_MODULE_PLAN_ROSTER.len(), 2);
        assert_eq!(module_support.len(), 22);
        assert_eq!(
            complete
                .iter()
                .filter(|spec| {
                    !INDEPENDENT_MODULE_PLAN_ROSTER
                        .iter()
                        .any(|row| row.0 == spec.unit)
                })
                .count(),
            65
        );
    }

    fn assert_opening_coverage_control(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        data: &Fixture,
    ) {
        let mut reads = replay(data);
        assert_eq!(run_data(seed, view, data, &mut reads, false), Ok(67));
        assert_eq!(*reads.events.borrow(), expected_events());
        // Missing own-source coverage gates consumer entry and retains
        // every closing check.
        let mut missing = replay(data);
        let sources = missing.before.sources.as_mut().unwrap();
        let native = sources
            .iter()
            .position(|source| source.unit == "Context(Native)")
            .expect("own native source present before independent opening coverage control");
        assert_eq!(sources[native], data.sources[native]);
        assert_eq!(sources.remove(native), data.sources[native]);
        assert_eq!(
            run_data(seed, view, data, &mut missing, false),
            Err(SourceError::SourceCoverage)
        );
        assert_eq!(
            *missing.events.borrow(),
            vec![
                Event::Check(Phase::Before),
                Event::Compiler(Phase::Before),
                Event::Sources(Phase::Before),
                Event::Sources(Phase::After),
                Event::Compiler(Phase::After),
                Event::Check(Phase::After),
            ]
        );
    }

    fn assert_postcapture_control(seed: &CapturedSeed, view: ValidationView<'_>, data: &Fixture) {
        for fail in [false, true] {
            handoff::check_seed(seed, view).expect("valid seed before disposable snapshot control");
            view.recheck()
                .expect("valid runtime before snapshot control");
            let root = seed.build_root.canonicalize().unwrap();
            let output = seed.out_dir.canonicalize().unwrap();
            assert_eq!(root, seed.build_root);
            assert_eq!(output, seed.out_dir);
            assert!(output.starts_with(&root));
            assert_eq!(
                fs::symlink_metadata(&root).unwrap().permissions().mode() & 0o777,
                0o700
            );
            let snapshot = seed
                .snapshots
                .first()
                .expect("captured disposable schema snapshot");
            let path = output.join(&snapshot.relative_path);
            assert_eq!(path.parent(), Some(output.as_path()));
            assert!(path.starts_with(&root));
            assert!(path.starts_with(&output));
            assert_eq!(path.canonicalize().unwrap(), path);
            let metadata = fs::symlink_metadata(&path).unwrap();
            let is_regular_file = metadata.is_file();
            assert!(is_regular_file);
            assert_eq!(metadata.nlink(), 1);
            let original = read_regular(&path).unwrap();
            assert_eq!(original, snapshot.bytes);
            assert_eq!(digest(&original), snapshot.sha256);
            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap();
            let opened = file.metadata().unwrap();
            assert!(opened.is_file());
            assert_eq!(opened.nlink(), 1);
            assert_eq!(
                (opened.dev(), opened.ino()),
                (metadata.dev(), metadata.ino())
            );
            let mut restore = SnapshotRestore { file, original };
            let mut interpreted = false;
            let refused = with_current_sources(seed, view, |inputs| {
                let count = inspect_inputs(inputs, data);
                let changed = restore
                    .original
                    .first()
                    .copied()
                    .expect("nonempty schema snapshot")
                    ^ 1_u8;
                restore.file.rewind().unwrap();
                restore.file.write_all(&[changed]).unwrap();
                interpreted = true;
                assert_ne!(read_regular(&path).unwrap(), restore.original);
                assert_eq!(
                    seed.recheck_snapshots(),
                    Err("stale application schema snapshot".to_owned())
                );
                if fail {
                    Err(ConsumerError::UnreviewedSource)
                } else {
                    Ok::<_, ConsumerError>(count)
                }
            });
            // Restore before result assertions; the guard also restores on unwind.
            restore
                .restore()
                .expect("restore after source interpretation");
            assert_eq!(read_regular(&path).unwrap(), restore.original);
            handoff::check_seed(seed, view).expect("restored captured seed");
            view.recheck().expect("restored captured runtime");
            assert!(interpreted);
            assert_eq!(refused, Err(SourceError::Binding));
        }
    }

    fn expected_programs(view: ValidationView<'_>) -> BTreeMap<String, String> {
        let mut expected = BTreeMap::new();
        for declaration in view.graph()["declarations"].as_array().unwrap() {
            for program in declaration["programs"].as_array().unwrap() {
                assert!(
                    expected
                        .insert(
                            program["identity"].as_str().unwrap().to_owned(),
                            program["pattern"].as_str().unwrap().to_owned(),
                        )
                        .is_none()
                );
            }
        }
        let (hostname, pattern) = view.runtime_hostname();
        assert!(
            expected
                .insert(hostname.to_owned(), pattern.to_owned())
                .is_none()
        );
        expected
    }

    struct ProgramProjection {
        certificates: Vec<(String, String, HalfSearchCertificate)>,
        configurations: Vec<ProgramConfiguration>,
        histories: work::SourceHistories,
        expected_declarations: BTreeSet<(String, String)>,
        expected_expansions: BTreeMap<(String, String), String>,
    }

    struct ProgramConfiguration {
        identity: String,
        match_kind: regex_automata::MatchKind,
        nfa_bytes: Option<usize>,
        hybrid_bytes: usize,
        pool: usize,
    }

    struct ProgramInspection {
        calls: work::SourceCallCensus,
        projection: Result<ProgramProjection, String>,
    }

    fn certificate_projection(
        inputs: &SourceInputs<'_>,
        seed: &CapturedSeed,
        view: ValidationView<'_>,
    ) -> Result<ProgramInspection, String> {
        let inspection = programs::inspect_current_programs(inputs, seed, view)
            .map_err(|error| format!("{error:?}"))?;
        let projection = inspection
            .programs
            .map_err(|error| format!("{error:?}"))
            .map(|data| ProgramProjection {
                certificates: data
                    .certificates
                    .into_iter()
                    .map(|row| {
                        (
                            row.identity.to_owned(),
                            row.pattern.to_owned(),
                            row.certificate,
                        )
                    })
                    .collect(),
                configurations: data
                    .configurations
                    .into_iter()
                    .map(|(identity, config)| ProgramConfiguration {
                        identity: identity.to_owned(),
                        match_kind: config.get_match_kind(),
                        nfa_bytes: config.get_nfa_size_limit(),
                        hybrid_bytes: config.get_hybrid_cache_capacity(),
                        pool: config.get_pool_capacity(),
                    })
                    .collect(),
                histories: data.histories,
                expected_expansions: view.graph()["declarations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| {
                        (
                            (
                                row["owner"].as_str().unwrap().to_owned(),
                                row["marker"].as_str().unwrap().to_owned(),
                            ),
                            row["expansion_sha256"].as_str().unwrap().to_owned(),
                        )
                    })
                    .collect(),
                expected_declarations: view.graph()["declarations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|row| {
                        (
                            row["owner"].as_str().unwrap().to_owned(),
                            row["marker"].as_str().unwrap().to_owned(),
                        )
                    })
                    .collect(),
            });
        Ok(ProgramInspection {
            calls: inspection.calls,
            projection,
        })
    }

    fn seed_with_changed_rust(seed: &CapturedSeed) -> CapturedSeed {
        CapturedSeed {
            identity_sha256: seed.identity_sha256.clone(),
            manifest_bytes: seed.manifest_bytes.clone(),
            rust: [seed.rust.as_slice(), b" "].concat(),
            build_root: seed.build_root.clone(),
            out_dir: seed.out_dir.clone(),
            snapshots: seed.snapshots.clone(),
        }
    }

    fn assert_changed_seed_refusals(changed: &CapturedSeed, view: ValidationView<'_>) {
        assert_eq!(
            programs::bind_current(changed, view, &[]),
            Err(programs::Refusal::Binding)
        );
        let refused =
            with_current_sources(changed, view, |_inputs| -> Result<usize, ConsumerError> {
                panic!("binding drift must precede interpretation")
            });
        assert_eq!(refused, Err(SourceError::Binding));
    }

    #[test]
    fn actual_sources_are_consumed_inside_the_bound_window() {
        let checked = with_current_descriptor(|seed, descriptor, dependencies| {
            let view = descriptor.validation_view().unwrap();
            let data = fixture(seed, view);
            assert_roster();
            let mut caller_setup = None;
            let mut caller_projection = None;
            let mut caller_calls = None;
            let mut program_certificates = None;
            let mut registry_projection = None;
            let mut registry_acceptance = None;
            let mut history_seed_refusal = None;
            let mut normalized_parent = None;
            let mut current_types = None;
            let expected_programs = expected_programs(view);
            let changed = seed_with_changed_rust(seed);
            assert_ne!(changed.rust, seed.rust);
            let actual = with_current_sources(seed, view, |inputs| {
                let count = inspect_inputs(inputs, &data);
                normalized_parent = Some(type_support::current_parent(inputs));
                current_types = Some(type_support::inspect(inputs, seed));
                history_seed_refusal =
                    Some(work::source_search_histories(inputs, &changed, view).map(|_| ()));
                caller_setup = Some(work::consumed_source_setup(inputs, seed, view));
                let caller = work::inspect_caller_sources(inputs, seed, view, 1);
                let first_projection = match caller {
                    Ok(inspection) => {
                        caller_calls = Some(inspection.functions);
                        inspection.contract
                    }
                    Err(error) => Err(error),
                };
                caller_projection = Some([
                    first_projection,
                    work::join_caller_sources(inputs, seed, view, 0),
                ]);
                program_certificates = Some(certificate_projection(inputs, seed, view));
                let manifest: Value = serde_json::from_slice(&seed.manifest_bytes).unwrap();
                let lock_witness = manifest_lock_witness(&manifest).to_owned();
                let projection = dependencies.registry(&manifest);
                registry_acceptance = Some(match &projection {
                    Ok(registry) => premises::validate_dependencies(
                        registry,
                        dependencies.engine_source(),
                        dependencies.engine_features(),
                    ),
                    Err(_) => Err(premises::Refusal::RegistryCoverage),
                });
                registry_projection = Some((projection, lock_witness));
                Ok::<_, ConsumerError>(count)
            });
            assert_eq!(actual, Ok(67));
            assert_source_closing_controls(seed, view, &data, &changed);
            Ok((
                caller_setup,
                caller_projection,
                caller_calls,
                program_certificates,
                expected_programs,
                registry_projection,
                registry_acceptance,
                history_seed_refusal,
                normalized_parent,
                current_types,
            ))
        })
        .unwrap();
        // Consume only after both source and outer descriptor checks close.
        let (
            caller_setup,
            caller_projection,
            caller_calls,
            program_certificates,
            expected_programs,
            registry_projection,
            registry_acceptance,
            history_seed_refusal,
            normalized_parent,
            current_types,
        ) = checked;
        assert_eq!(normalized_parent, Some(Ok(())));
        type_support::assert_current(&current_types.unwrap());
        assert_eq!(
            history_seed_refusal,
            Some(Err(work::HistoryRefusal::OpeningSeed))
        );
        work::assert_consumed_projection(caller_projection.unwrap());
        let attached = program_certificates.unwrap();
        assert_eq!(attached.as_ref().map(|_| ()), Ok(()));
        let inspection = attached.unwrap();
        assert_eq!(inspection.projection.as_ref().map(|_| ()), Ok(()));
        let projection = inspection.projection.unwrap();
        assert_current_call_census(&inspection.calls, &projection, &caller_calls.unwrap());
        assert_program_projection(projection, &expected_programs);
        let (resolved_registry, lock_witness) = registry_projection.unwrap();
        assert_eq!(resolved_registry.as_ref().map(|_| ()), Ok(()));
        assert_registry_projection(&resolved_registry.unwrap(), &lock_witness);
        assert_eq!(
            registry_acceptance,
            Some(Ok(premises::Qualification::Unqualified))
        );
        assert_eq!(caller_setup, Some(Ok(())));
    }

    fn manifest_lock_witness(manifest: &Value) -> &str {
        manifest["identity"]["inputs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["kind"] == "Lockfile" && row["id"] == "Cargo.lock")
            .unwrap()["sha256"]
            .as_str()
            .unwrap()
    }

    fn assert_source_closing_controls(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        data: &Fixture,
        changed: &CapturedSeed,
    ) {
        assert_opening_coverage_control(seed, view, data);
        assert_postcapture_control(seed, view, data);
        assert_changed_seed_refusals(changed, view);
    }

    fn assert_current_call_census(
        census: &work::SourceCallCensus,
        projection: &ProgramProjection,
        caller: &BTreeMap<String, Vec<OriginalCall>>,
    ) {
        assert_current_declaration_census(census, projection);
        assert_current_coordinator_census(census, projection.expected_declarations.len());
        assert_current_caller_census(caller);
    }

    fn assert_current_declaration_census(
        census: &work::SourceCallCensus,
        projection: &ProgramProjection,
    ) {
        let expected = &projection.expected_declarations;
        assert!(!expected.is_empty());
        assert_eq!(
            census.declarations.len(),
            expected.len(),
            "all selected declaration call observations must cross the closing window"
        );
        assert_eq!(
            census
                .declarations
                .iter()
                .map(|row| (row.owner.clone(), row.marker.clone()))
                .collect::<BTreeSet<_>>(),
            *expected
        );
        for declaration in &census.declarations {
            assert_eq!(
                Some(&declaration.expansion_sha256),
                projection
                    .expected_expansions
                    .get(&(declaration.owner.clone(), declaration.marker.clone()))
            );
            let functions = declaration.functions.as_ref().unwrap();
            assert!(!functions.is_empty());
            assert!(functions.keys().any(|name| name.ends_with("::is_valid")));
            for (function, calls) in functions {
                for (ordinal, call) in calls.iter().enumerate() {
                    assert_eq!(call.function, *function);
                    assert_eq!(call.ordinal, ordinal);
                }
            }
        }
    }

    fn assert_current_coordinator_census(
        census: &work::SourceCallCensus,
        expected_declaration_count: usize,
    ) {
        assert_eq!(census.coordinator.len(), 22);
        assert_eq!(census.formats["formats::uuid"].len(), 7);
        assert!(
            census.formats["formats::uuid"]
                .iter()
                .any(|call| call.callee == "as_out")
        );
        assert!(
            census.formats["formats::uuid"]
                .iter()
                .any(|call| call.callee == "is_ok")
        );
        assert!(
            census
                .formats
                .contains_key("formats::HOSTNAME_PATTERN::<initializer>")
        );
        assert!(census.formats.contains_key("formats::hostname"));
        assert!(census.formats.contains_key("initialize_native"));
        assert!(
            census
                .forwarding
                .contains_key("Native::initialize_native_schemas")
        );
        assert!(
            census.forwarding["Native::initialize_native_schemas_with_cell"]
                .iter()
                .any(|call| call.callee == "get_or_init")
        );
        assert_eq!(
            census.dispatch["initialize_native"]
                .iter()
                .filter(|call| call.callee.ends_with("initialize_regexes"))
                .count(),
            expected_declaration_count
        );
        assert!(census.dispatch.contains_key("validate_native"));
    }

    fn assert_current_caller_census(caller: &BTreeMap<String, Vec<OriginalCall>>) {
        let module_helpers = [
            "Caller(CorePrepare)::validate_modules",
            "Caller(CorePrepare)::prepare_modules",
            "Context(ExchangeRun)::run_receiver_stage",
            "Context(ExchangeRun)::run_bidder_sink",
        ];
        assert_eq!(caller.len(), 41);
        assert_eq!(
            caller
                .keys()
                .filter(|name| !module_helpers.contains(&name.as_str()))
                .count(),
            37
        );
        for helper in module_helpers {
            assert!(caller.contains_key(helper), "{helper}");
        }
        assert!(
            caller["Context(ExchangeRun)::run_auction"]
                .iter()
                .any(|call| call.callee == "fold_prefanout_bookkeeping")
        );
        assert!(
            caller["Context(ExchangeRun)::fold_prefanout_bookkeeping"]
                .iter()
                .any(|call| call.callee == "entry")
        );
        assert!(caller.contains_key("Context(ExchangeRun)::fold_prefanout_bookkeeping"));
        for extracted in [
            "Context(ExchangeSplit)::discover_participation",
            "Context(ExchangeSplit)::capture_grouped_request",
            "Context(ExchangeSplit)::BidderParticipation::bidder_imps",
            "Context(ExchangeSplit)::BidderParticipation::take_disabled_bidder_warnings",
        ] {
            assert!(caller.contains_key(extracted), "{extracted}");
        }
    }

    #[expect(
        clippy::print_stderr,
        reason = "libtest must capture source census data"
    )]
    fn assert_profiles(histories: &work::SourceHistories) {
        let profiles = &histories.profiles;
        let declarations = &histories.declarations;
        assert_eq!(profiles.len(), declarations.len());
        // Sixteen public wrapper maps plus four programs' constructor,
        // readiness accessor and initializer accessor/probe sites.
        assert_eq!(
            profiles
                .iter()
                .map(|row| row.factory_sites.len())
                .sum::<usize>(),
            32
        );
        for (profile, declaration) in profiles.iter().zip(declarations) {
            assert_eq!(profile.owner, declaration.owner);
            assert_eq!(profile.marker, declaration.marker);
            assert!(
                !profile.factory_sites.is_empty(),
                "zero-regex factories still map their owned wrapper"
            );
            eprintln!(
                "schema-helper-declaration/{}/{}: {} validation sites",
                profile.owner,
                profile.marker,
                profile.sites.len()
            );
            for site in &profile.sites {
                eprintln!(
                    "schema-helper-site/{}/{}: {}",
                    profile.owner,
                    profile.marker,
                    serde_json::to_string(site).unwrap()
                );
            }
            for site in &profile.factory_sites {
                eprintln!(
                    "schema-factory-site/{}/{}: {}",
                    profile.owner,
                    profile.marker,
                    serde_json::to_string(site).unwrap()
                );
            }
        }
        let retained = profiles
            .iter()
            .map(|profile| {
                profile.bounds.as_ref().is_ok_and(|bounds| {
                    bounds.node_cap() == histories.input_limits.nodes
                        && (
                            bounds.population().factories,
                            bounds.population().validations,
                        ) == (1, 1)
                        && bounds.check_own_source_populations() == Ok(())
                })
            })
            .collect::<Vec<_>>();
        assert_eq!(
            retained,
            vec![true; 16],
            "same-window profiles must retain complete coupled source bounds, including zero-regex declarations"
        );
    }

    fn assert_program_projection(
        attached: ProgramProjection,
        expected_programs: &BTreeMap<String, String>,
    ) {
        let ProgramProjection {
            certificates: rows,
            configurations,
            histories,
            expected_declarations,
            ..
        } = attached;
        assert_eq!(
            histories.input_limits,
            SchemaInputLimits {
                serialized_bytes: 0x0001_0000,
                nodes: 4_096,
                depth: 32,
            }
        );
        assert_eq!(configurations.len(), expected_programs.len());
        assert_eq!(
            configurations
                .iter()
                .map(|row| row.identity.as_str())
                .collect::<BTreeSet<_>>(),
            expected_programs.keys().map(String::as_str).collect()
        );
        for config in configurations {
            assert_eq!(config.match_kind, regex_automata::MatchKind::LeftmostFirst);
            assert_eq!(
                (config.nfa_bytes, config.hybrid_bytes, config.pool),
                (Some(0x0001_0000), 0x0001_0000, 1)
            );
        }
        assert_profiles(&histories);
        assert_search_histories(&histories, &expected_declarations);
        assert_eq!(rows.len(), 5, "independent current-program cross-check");
        assert_eq!(
            rows.iter()
                .map(|(id, pattern, _)| (id.clone(), pattern.clone()))
                .collect::<BTreeMap<_, _>>(),
            *expected_programs
        );
        assert_eq!(
            rows.iter()
                .filter(|(_, _, certificate)| certificate.direction == HalfDirection::CoreForward)
                .count(),
            4
        );
        assert_eq!(
            rows.iter()
                .filter(
                    |(_, _, certificate)| certificate.direction == HalfDirection::ReverseAnchored
                )
                .count(),
            1
        );
    }

    fn assert_search_histories(
        data: &work::SourceHistories,
        expected_declarations: &BTreeSet<(String, String)>,
    ) {
        let declarations = &data.declarations;
        let histories = &data.searches;
        assert!(!expected_declarations.is_empty());
        let actual_declarations = declarations
            .iter()
            .map(|row| (row.owner.clone(), row.marker.clone()))
            .collect::<BTreeSet<_>>();
        assert_eq!(actual_declarations.len(), declarations.len());
        assert_eq!(actual_declarations, *expected_declarations);
        let populations = declarations
            .iter()
            .flat_map(|row| &row.programs)
            .collect::<Vec<_>>();
        assert_eq!(populations.len(), 4);
        for row in &populations {
            assert_eq!(row.cache_constructions_upper, 1);
            assert!(histories.contains(&row.history));
        }
        for row in declarations {
            assert_eq!(
                row.hostname_callbacks_per_validation,
                row.hostname_callbacks_upper
            );
        }
        // Each generated pattern occurs in one property pass. Three distinct
        // arms use the shared digit pattern; the other patterns occur once.
        // ECMA translation normalizes \\d to [0-9]; equal pattern text in
        // separate owners must still retain the two different call bounds.
        // These are cap-based upper bounds, not attained-input observations.
        let hostname = histories
            .iter()
            .find(|row| row.pattern == HOSTNAME_SOURCE)
            .unwrap();
        assert_eq!(hostname.input_bytes, 255);
        assert_eq!(hostname.calls, 1);
        assert_eq!(histories.len(), 5);
        assert_eq!(
            histories
                .iter()
                .filter(|row| row.identity != hostname.identity)
                .map(|row| (row.pattern.as_str(), row.input_bytes, row.calls))
                .collect::<BTreeSet<_>>(),
            BTreeSet::from([
                ("^[0-9]+$", 0x0001_0000, 12_288),
                ("^[0-9]+$", 0x0001_0000, 4_096),
                (r"\.[a-zA-Z]{2,3}$", 0x0001_0000, 4_096),
                (r"^[0-9]+(\.[0-9]+)?$", 0x0001_0000, 4_096),
            ])
        );
    }

    fn assert_registry_projection(registry_projection: &RegistryProjection, lock_witness: &str) {
        assert_eq!(registry_projection.packages.len(), 7);
        for (name, version, checksum) in [
            (
                "serde",
                "1.0.229",
                "4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba",
            ),
            (
                "serde_core",
                "1.0.229",
                "67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48",
            ),
            (
                "serde_json",
                "1.0.150",
                "e8014e44b4736ed0538adeecded0fce2a272f22dc9578a7eb6b2d9993c74cfb9",
            ),
            (
                "itoa",
                "1.0.19",
                "3bd1574e617a9a6c1f8f8181bd7e841e1f20e4277607ef28945765188d6284d4",
            ),
            (
                "zmij",
                "1.0.23",
                "29666d0abbfad1e3dc4dcf6144730dd3a3ab225bbbdac83319345b1b44ccfc1b",
            ),
            (
                "uuid-simd",
                "0.8.0",
                "23b082222b4f6619906941c17eb2297fff4c2fb96cb60164170522942a200bd8",
            ),
            (
                "vsimd",
                "0.8.0",
                "5c3082ca00d5a5ef149bb8b555a72ae84c9c59f7250f013ac822ac2e49b19c64",
            ),
        ] {
            let package = &registry_projection.packages[name];
            assert!(!package.package_id.is_empty());
            assert_eq!(package.version, version);
            assert_eq!(
                package.source,
                "registry+https://github.com/rust-lang/crates.io-index"
            );
            assert_eq!(package.checksum, checksum);
        }
        for (name, features) in [
            (
                "serde",
                &["alloc", "default", "derive", "rc", "serde_derive", "std"][..],
            ),
            (
                "serde_core",
                &["alloc", "default", "rc", "result", "std"][..],
            ),
            (
                "serde_json",
                &["default", "float_roundtrip", "raw_value", "std"][..],
            ),
            ("itoa", &[][..]),
            ("zmij", &[][..]),
            ("uuid-simd", &["alloc", "detect", "std"][..]),
            ("vsimd", &["alloc", "detect", "std"][..]),
        ] {
            assert_eq!(
                registry_projection.packages[name].features,
                features
                    .iter()
                    .map(|feature| (*feature).to_owned())
                    .collect::<BTreeSet<_>>()
            );
        }
        assert_eq!(registry_projection.lock_sha256, lock_witness);
    }

    #[test]
    fn compiler_identity_must_match_the_sealed_seed() {
        with_current_descriptor(|seed, descriptor, _dependencies| {
            let view = descriptor.validation_view().unwrap();
            let data = fixture(seed, view);
            let mut valid = replay(&data);
            assert_eq!(run_data(seed, view, &data, &mut valid, false), Ok(67));
            for phase in [Phase::Before, Phase::After] {
                for change_path in [true, false] {
                    let mut reads = replay(&data);
                    let round = match phase {
                        Phase::Before => &mut reads.before,
                        Phase::After => &mut reads.after,
                    };
                    let compiler = round.compiler.as_mut().unwrap();
                    if change_path {
                        compiler.executable = compiler.executable.with_file_name("unmatched-rustc");
                    } else {
                        compiler.verbose.push_str("\nunmatched compiler identity\n");
                    }
                    assert_ne!(*compiler, data.expected);
                    assert_eq!(
                        run_data(seed, view, &data, &mut reads, false),
                        Err(SourceError::CompilerBinding)
                    );
                }
            }
            // Probe availability is independent of path/version correspondence.
            for (phase, fail) in [
                (Phase::Before, false),
                (Phase::After, false),
                (Phase::After, true),
            ] {
                let mut unavailable = replay(&data);
                let round = match phase {
                    Phase::Before => &mut unavailable.before,
                    Phase::After => &mut unavailable.after,
                };
                assert_eq!(round.compiler, Ok(data.expected.clone()));
                round.compiler = Err(());
                assert_eq!(
                    run_data(seed, view, &data, &mut unavailable, fail),
                    Err(SourceError::CompilerBinding)
                );
                if phase == Phase::After {
                    assert_eq!(*unavailable.events.borrow(), expected_events());
                } else {
                    assert!(!unavailable.events.borrow().contains(&Event::Interpret));
                }
            }
            let mut agreeing = replay(&data);
            agreeing
                .before
                .compiler
                .as_mut()
                .unwrap()
                .verbose
                .push_str("\nunmatched compiler identity\n");
            agreeing
                .after
                .compiler
                .clone_from(&agreeing.before.compiler);
            assert_eq!(agreeing.before.compiler, agreeing.after.compiler);
            assert_ne!(agreeing.before.compiler, Ok(data.expected.clone()));
            assert_eq!(
                run_data(seed, view, &data, &mut agreeing, false),
                Err(SourceError::CompilerBinding)
            );
            Ok(())
        })
        .unwrap();
    }

    fn assert_type_support_coverage_control(
        seed: &CapturedSeed,
        view: ValidationView<'_>,
        data: &Fixture,
        phase: Phase,
    ) {
        let mut partial = replay(data);
        let round = match phase {
            Phase::Before => &mut partial.before,
            Phase::After => &mut partial.after,
        };
        let sources = round.sources.as_mut().unwrap();
        let before_count = sources.len();
        sources.retain(|source| {
            !INDEPENDENT_TYPE_SUPPORT_ROSTER
                .iter()
                .any(|(unit, _)| source.unit == source_unit_label(*unit))
        });
        assert_eq!(before_count.checked_sub(sources.len()), Some(13));
        assert_eq!(sources.len(), 54);
        assert_eq!(
            sources
                .iter()
                .filter(|source| {
                    !INDEPENDENT_MODULE_SEAM_ROSTER
                        .iter()
                        .chain(&INDEPENDENT_MODULE_PLAN_ROSTER)
                        .any(|(unit, _)| source.unit == source_unit_label(*unit))
                })
                .count(),
            32
        );
        assert_eq!(
            sources
                .iter()
                .map(|source| source.unit.clone())
                .collect::<Vec<_>>(),
            INDEPENDENT_SOURCE_ROSTER
                .iter()
                .chain(&INDEPENDENT_CALLER_SUPPORT_ROSTER)
                .chain(&INDEPENDENT_MODULE_SEAM_ROSTER)
                .chain(&INDEPENDENT_MODULE_PLAN_ROSTER)
                .map(|(unit, _)| source_unit_label(*unit))
                .collect::<Vec<_>>()
        );
        assert_eq!(
            run_data(seed, view, data, &mut partial, false),
            Err(SourceError::SourceCoverage)
        );
        assert_eq!(
            partial.events.borrow().contains(&Event::Interpret),
            phase == Phase::After
        );
        assert_eq!(
            partial.events.borrow().last(),
            Some(&Event::Check(Phase::After))
        );
    }

    fn assert_coverage_controls(seed: &CapturedSeed, view: ValidationView<'_>, data: &Fixture) {
        for phase in [Phase::Before, Phase::After] {
            assert_type_support_coverage_control(seed, view, data, phase);
            let mut empty = replay(data);
            let empty_round = match phase {
                Phase::Before => &mut empty.before,
                Phase::After => &mut empty.after,
            };
            let sources = empty_round.sources.as_mut().unwrap();
            assert!(!sources.is_empty());
            sources.clear();
            assert_eq!(
                run_data(seed, view, data, &mut empty, false),
                Err(SourceError::SourceCoverage)
            );
            for (unit, relative) in [
                ("Nfa", "vendor/regex-automata/src/nfa/thompson/nfa.rs"),
                ("CoreOption", "core/src/option.rs"),
            ] {
                assert!(!data.sources.iter().any(|source| source.unit == unit));
                let mut legacy = replay(data);
                let legacy_round = match phase {
                    Phase::Before => &mut legacy.before,
                    Phase::After => &mut legacy.after,
                };
                let bytes = b"retired source record".to_vec();
                legacy_round.sources.as_mut().unwrap().push(SourceData {
                    unit: unit.to_owned(),
                    path: Path::new("/retired-source-window").join(relative),
                    sha256: digest(&bytes),
                    bytes: bytes.into(),
                });
                assert_eq!(
                    run_data(seed, view, data, &mut legacy, false),
                    Err(SourceError::SourceCoverage),
                    "{phase:?}: retired {unit} record is an extra source"
                );
                assert_eq!(
                    legacy.events.borrow().contains(&Event::Interpret),
                    phase == Phase::After
                );
                assert_eq!(
                    legacy.events.borrow().last(),
                    Some(&Event::Check(Phase::After))
                );
            }
            for (index, original) in data.sources.iter().enumerate() {
                let mut missing = replay(data);
                let missing_round = match phase {
                    Phase::Before => &mut missing.before,
                    Phase::After => &mut missing.after,
                };
                assert_eq!(
                    missing_round.sources.as_mut().unwrap().remove(index),
                    *original
                );
                assert_eq!(
                    run_data(seed, view, data, &mut missing, false),
                    Err(SourceError::SourceCoverage)
                );
                let mut duplicate = replay(data);
                let duplicate_round = match phase {
                    Phase::Before => &mut duplicate.before,
                    Phase::After => &mut duplicate.after,
                };
                duplicate_round
                    .sources
                    .as_mut()
                    .unwrap()
                    .push(original.clone());
                assert_eq!(
                    run_data(seed, view, data, &mut duplicate, false),
                    Err(SourceError::SourceCoverage)
                );
            }
            let mut extra = replay(data);
            let mut unknown = data.sources.first().unwrap().clone();
            unknown.unit = "UnreviewedSourceUnit".to_owned();
            let extra_round = match phase {
                Phase::Before => &mut extra.before,
                Phase::After => &mut extra.after,
            };
            extra_round.sources.as_mut().unwrap().push(unknown);
            assert_eq!(
                run_data(seed, view, data, &mut extra, false),
                Err(SourceError::SourceCoverage)
            );
        }
    }

    fn assert_hash_controls(seed: &CapturedSeed, view: ValidationView<'_>, data: &Fixture) {
        for (index, spec) in source_roster().enumerate() {
            for phase in [Phase::Before, Phase::After] {
                let mut reads = replay(data);
                let round = match phase {
                    Phase::Before => &mut reads.before,
                    Phase::After => &mut reads.after,
                };
                let source = round.sources.as_mut().unwrap().get_mut(index).unwrap();
                let original = &data.sources[index];
                assert_eq!(*source, *original);
                assert_eq!(source.sha256, digest(&source.bytes));
                assert_eq!(
                    read_regular(&source.path).unwrap().as_slice(),
                    original.bytes.as_ref()
                );
                let replacement = if source.sha256.starts_with('0') {
                    "1"
                } else {
                    "0"
                };
                source.sha256.replace_range(..1, replacement);
                assert_eq!(source.path, original.path);
                assert_eq!(source.bytes, original.bytes);
                assert_ne!(source.sha256, digest(&source.bytes));
                assert_eq!(
                    read_regular(&source.path).unwrap().as_slice(),
                    original.bytes.as_ref()
                );
                assert_eq!(
                    run_data(seed, view, data, &mut reads, false),
                    Err(SourceError::SourceChanged(spec.unit))
                );
            }
        }
    }

    #[test]
    fn source_roster_and_consumed_bytes_refuse_drift() {
        with_current_descriptor(|seed, descriptor, _dependencies| {
            let view = descriptor.validation_view().unwrap();
            let data = fixture(seed, view);
            let mut valid = replay(&data);
            assert_eq!(run_data(seed, view, &data, &mut valid, false), Ok(67));
            assert_coverage_controls(seed, view, &data);
            assert_hash_controls(seed, view, &data);
            for (index, spec) in source_roster().enumerate() {
                for phase in [Phase::Before, Phase::After] {
                    let mut reads = replay(&data);
                    let round = match phase {
                        Phase::Before => &mut reads.before,
                        Phase::After => &mut reads.after,
                    };
                    let source = round.sources.as_mut().unwrap().get_mut(index).unwrap();
                    assert_eq!(*source, data.sources[index]);
                    source.path = source.path.with_file_name("unmatched-source.rs");
                    assert_ne!(source.path, data.sources[index].path);
                    assert_eq!(
                        run_data(seed, view, &data, &mut reads, false),
                        Err(SourceError::SourcePath(spec.unit))
                    );
                }
                let mut drift = replay(&data);
                let changed = drift
                    .after
                    .sources
                    .as_mut()
                    .unwrap()
                    .get_mut(index)
                    .unwrap();
                assert_eq!(*changed, data.sources[index]);
                append_byte(changed, b' ');
                changed.sha256 = digest(&changed.bytes);
                assert_ne!(changed.bytes, data.sources[index].bytes);
                assert_eq!(
                    changed.sha256,
                    digest(&changed.bytes),
                    "self-consistent rehash is not approval"
                );
                assert_eq!(
                    run_data(seed, view, &data, &mut drift, false),
                    Err(SourceError::SourceChanged(spec.unit))
                );
                for phase in [Phase::Before, Phase::After] {
                    let mut unreadable = replay(&data);
                    let round = match phase {
                        Phase::Before => &mut unreadable.before,
                        Phase::After => &mut unreadable.after,
                    };
                    round.sources = Err(spec.unit);
                    assert_eq!(
                        run_data(seed, view, &data, &mut unreadable, false),
                        Err(SourceError::SourceRead(spec.unit))
                    );
                }
            }
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn interpretation_errors_still_close_the_source_window() {
        with_current_descriptor(|seed, descriptor, _dependencies| {
            let view = descriptor.validation_view().unwrap();
            let data = fixture(seed, view);
            let mut positive = replay(&data);
            assert_eq!(run_data(seed, view, &data, &mut positive, false), Ok(67));
            assert_eq!(*positive.events.borrow(), expected_events());
            let mut refused = replay(&data);
            assert_eq!(
                run_data(seed, view, &data, &mut refused, true),
                Err(SourceError::Interpretation(ConsumerError::UnreviewedSource))
            );
            assert_eq!(*refused.events.borrow(), expected_events());
            for (index, spec) in source_roster().enumerate() {
                let mut drift = replay(&data);
                let changed = drift
                    .after
                    .sources
                    .as_mut()
                    .unwrap()
                    .get_mut(index)
                    .unwrap();
                assert_eq!(*changed, data.sources[index]);
                append_byte(changed, b' ');
                changed.sha256 = digest(&changed.bytes);
                assert_eq!(
                    run_data(seed, view, &data, &mut drift, true),
                    Err(SourceError::SourceChanged(spec.unit))
                );
                assert_eq!(*drift.events.borrow(), expected_events());
                let mut unreadable = replay(&data);
                unreadable.after.sources = Err(spec.unit);
                assert_eq!(
                    run_data(seed, view, &data, &mut unreadable, true),
                    Err(SourceError::SourceRead(spec.unit))
                );
                assert_eq!(*unreadable.events.borrow(), expected_events());
            }
            let mut stale_compiler = replay(&data);
            stale_compiler
                .after
                .compiler
                .as_mut()
                .unwrap()
                .verbose
                .push_str("\nunmatched compiler identity\n");
            assert_eq!(
                run_data(seed, view, &data, &mut stale_compiler, true),
                Err(SourceError::CompilerBinding)
            );
            assert_eq!(*stale_compiler.events.borrow(), expected_events());
            let mut simultaneous = replay(&data);
            assert_eq!(simultaneous.after.compiler, Ok(data.expected.clone()));
            assert_eq!(simultaneous.after.sources, Ok(data.sources.clone()));
            simultaneous.after.sources = Err(SourceUnit::Context(SourceRole::Native));
            simultaneous.after.compiler = Err(());
            assert_eq!(
                run_data(seed, view, &data, &mut simultaneous, true),
                Err(SourceError::CompilerBinding)
            );
            assert_eq!(*simultaneous.events.borrow(), expected_events());
            Ok(())
        })
        .unwrap();
    }
}
