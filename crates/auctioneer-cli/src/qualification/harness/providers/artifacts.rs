use super::super::{HarnessError, Result, io, process};
use super::preparation::{self, FILE_CAP, INPUT_CAP, Preparation, RECEIPT_CAP};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::ffi::OsString;
use std::fs;
use std::io::{Error as IoError, ErrorKind};
use std::path::{Path, PathBuf};
use std::str::from_utf8;
use std::time::{SystemTime, UNIX_EPOCH};

const CARGO_CAP: usize = 8 << 20;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureBuildRequest {
    pub preparation: Preparation,
    pub cargo_json_lines: String,
    pub started_ms: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuildReceipt {
    pub artifact: PathBuf,
    pub artifact_sha256: String,
    pub source_sha256: String,
    pub fixture_metadata_sha256: String,
    pub started_ms: u64,
    pub target: String,
    pub profile: String,
    pub build_features: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageSpinRequest {
    pub preparation: Preparation,
    pub build: BuildReceipt,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageFastlyRequest {
    pub preparation: Preparation,
    pub build: BuildReceipt,
    pub bundle_root: PathBuf,
    pub attestation: ReleaseAttestation,
}

// Cargo messages contain evolving compiler-owned fields. Retain only the typed
// identity fields after checking each entire record's byte/node/depth bounds.
#[derive(Debug, Deserialize)]
struct CargoMessage {
    reason: String,
    target: Option<CargoTarget>,
    #[serde(default)]
    features: Vec<String>,
    #[serde(default)]
    filenames: Vec<PathBuf>,
    profile: Option<CargoProfile>,
    success: Option<bool>,
    fresh: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct CargoTarget {
    name: String,
    #[serde(default)]
    kind: Vec<String>,
    #[serde(default)]
    crate_types: Vec<String>,
    #[serde(default)]
    src_path: PathBuf,
}

#[derive(Debug, Deserialize)]
struct CargoProfile {
    opt_level: String,
    debug_assertions: bool,
    test: bool,
}

#[derive(Debug)]
struct SelectedArtifact {
    path: PathBuf,
    #[cfg(unix)]
    cargo_bin_proven: bool,
}

pub async fn capture_build(
    input: &Path,
    supervisor: &process::Supervisor,
) -> Result<serde_json::Value> {
    let cap = RECEIPT_CAP
        .checked_add(CARGO_CAP)
        .ok_or(HarnessError::new("input_limit"))?;
    let request: CaptureBuildRequest = io::read_json(input, cap)?;
    let receipt = capture(
        &request.preparation,
        &request.cargo_json_lines,
        request.started_ms,
        supervisor,
    )
    .await?;
    serde_json::to_value(receipt).map_err(|_error| HarnessError::new("invalid_input"))
}

fn cargo_messages(lines: &str) -> Result<Vec<CargoMessage>> {
    if lines.len() > CARGO_CAP {
        return Err(HarnessError::new("artifact_identity"));
    }
    let mut messages = Vec::new();
    for line in lines.trim().lines() {
        if messages.len() >= 10_000 {
            return Err(HarnessError::new("artifact_identity"));
        }
        auctioneer_runtime::count_json_nodes(line.as_bytes(), 1 << 16)
            .map_err(|_error| HarnessError::new("artifact_identity"))?;
        let _bounded_depth: serde_json::Value =
            serde_json::from_str(line).map_err(|_error| HarnessError::new("artifact_identity"))?;
        let message: CargoMessage =
            serde_json::from_str(line).map_err(|_error| HarnessError::new("artifact_identity"))?;
        if message.features.len() > 128 || message.filenames.len() > 128 {
            return Err(HarnessError::new("artifact_identity"));
        }
        messages.push(message);
    }
    if !messages
        .last()
        .is_some_and(|message| message.reason == "build-finished" && message.success == Some(true))
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    Ok(messages)
}

enum ConfigLibrary {
    Guest,
    Host,
}

fn config_library(preparation: &Preparation, message: &CargoMessage) -> Result<ConfigLibrary> {
    let target = message
        .target
        .as_ref()
        .ok_or(HarnessError::new("artifact_identity"))?;
    let source = preparation
        .repo_root
        .join("crates/auctioneer-config-data/src/lib.rs");
    if target.kind != ["lib"]
        || target.crate_types != ["lib"]
        || target.src_path.as_os_str() != source.as_os_str()
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    let mut library_file = None;
    let mut metadata_file = None;
    for file in &message.filenames {
        match file.extension().and_then(OsStr::to_str) {
            Some("rlib") if library_file.is_none() => library_file = Some(file),
            Some("rmeta") if metadata_file.is_none() => metadata_file = Some(file),
            _ => return Err(HarnessError::new("artifact_identity")),
        }
    }
    let library = library_file.ok_or(HarnessError::new("artifact_identity"))?;
    let metadata = metadata_file.ok_or(HarnessError::new("artifact_identity"))?;
    let metadata_stem = metadata
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or(HarnessError::new("artifact_identity"))?;
    let hash = metadata_stem
        .strip_prefix("libauctioneer_config_data-")
        .filter(|hash| preparation::hex(hash, 16))
        .ok_or(HarnessError::new("artifact_identity"))?;
    let guest = preparation
        .target_dir
        .join(&preparation.target)
        .join(&preparation.profile);
    let host = preparation.target_dir.join(&preparation.profile);
    let relative = Path::new("build")
        .join("auctioneer-config-data")
        .join(hash)
        .join("out");
    let guest_output = guest.join(&relative);
    let host_output = host.join(&relative);
    let metadata_name = format!("{metadata_stem}.rmeta");
    let library_name = format!("{metadata_stem}.rlib");
    let identity = if metadata.as_os_str() == guest_output.join(&metadata_name).as_os_str()
        && (library.as_os_str() == guest_output.join(&library_name).as_os_str()
            || library.as_os_str() == guest.join("libauctioneer_config_data.rlib").as_os_str())
    {
        ConfigLibrary::Guest
    } else if metadata.as_os_str() == host_output.join(&metadata_name).as_os_str()
        && library.as_os_str() == host_output.join(&library_name).as_os_str()
    {
        ConfigLibrary::Host
    } else {
        return Err(HarnessError::new("artifact_identity"));
    };
    let is_guest = matches!(identity, ConfigLibrary::Guest);
    let opt_level = if is_guest { "3" } else { "0" };
    if !message.profile.as_ref().is_some_and(|profile| {
        profile.opt_level == opt_level && !profile.debug_assertions && !profile.test
    }) {
        return Err(HarnessError::new("artifact_identity"));
    }
    if message.features != ["test-harness-override"] && (is_guest || !message.features.is_empty()) {
        return Err(HarnessError::new("build_feature_missing"));
    }
    Ok(identity)
}

fn select_artifact(preparation: &Preparation, lines: &str) -> Result<SelectedArtifact> {
    let provider = preparation.provider.as_str();
    let messages = cargo_messages(lines)?;
    let compiled: Vec<_> = messages
        .iter()
        .filter(|message| message.reason == "compiler-artifact")
        .collect();
    let config: Vec<_> = compiled
        .iter()
        .filter(|message| {
            message
                .target
                .as_ref()
                .is_some_and(|target| target.name == "auctioneer_config_data")
        })
        .collect();
    let mut guest_config = false;
    for message in config {
        guest_config |= matches!(config_library(preparation, message)?, ConfigLibrary::Guest);
    }
    if !guest_config {
        return Err(HarnessError::new("build_feature_missing"));
    }
    let underscore_name = format!("auctioneer_adapter_{provider}");
    let hyphen_name = format!("auctioneer-adapter-{provider}");
    let adapters: Vec<_> =
        compiled
            .iter()
            .filter(|message| {
                message.target.as_ref().is_some_and(|target| {
                    target.name == underscore_name || target.name == hyphen_name
                }) && message.filenames.iter().any(|file| {
                    file.extension()
                        .is_some_and(|extension| extension == "wasm")
                })
            })
            .collect();
    if adapters.len() != 1 {
        return Err(HarnessError::new("artifact_identity"));
    }
    let adapter = adapters
        .first()
        .ok_or(HarnessError::new("artifact_identity"))?;
    if adapter.features != [provider]
        || adapter.fresh == Some(true)
        || !adapter.profile.as_ref().is_some_and(|profile| {
            profile.opt_level == "3" && !profile.debug_assertions && !profile.test
        })
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    let emitted: Vec<_> = adapter
        .filenames
        .iter()
        .filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "wasm")
        })
        .collect();
    if emitted.len() != 1 {
        return Err(HarnessError::new("artifact_identity"));
    }
    Ok(SelectedArtifact {
        path: (*emitted
            .first()
            .ok_or(HarnessError::new("artifact_identity"))?)
        .clone(),
        #[cfg(unix)]
        cargo_bin_proven: provider == "fastly"
            && adapter.fresh == Some(false)
            && adapter.target.as_ref().is_some_and(|target| {
                target.name == "auctioneer-adapter-fastly"
                    && target.kind == ["bin"]
                    && target.crate_types == ["bin"]
                    && target.src_path.as_os_str()
                        == preparation
                            .repo_root
                            .join("crates/auctioneer-adapter-fastly/src/main.rs")
                            .as_os_str()
            }),
    })
}

#[cfg(unix)]
mod cargo_promotion {
    use super::{
        FILE_CAP, HarnessError, Path, PathBuf, Preparation, Result, SelectedArtifact, now_ms,
        preparation,
    };
    use rustix::fs::{Mode, OFlags, open};
    use rustix::process::geteuid;
    use sha2::{Digest as _, Sha256};
    use std::fs::{self, File, FileTimes};
    use std::io::{ErrorKind, Read as _, Seek as _, Write as _};
    use std::os::unix::fs::MetadataExt as _;
    use std::time::{SystemTime, UNIX_EPOCH};

    const INVALID: HarnessError = HarnessError::new("artifact_identity");

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    struct FileState {
        identity: (u64, u64),
        links: u64,
        mode: u32,
        len: u64,
        modified: SystemTime,
        changed: (i64, i64),
    }

    fn state(file: &File) -> Result<FileState> {
        let metadata = file.metadata().map_err(|_error| INVALID)?;
        if !metadata.is_file() || metadata.uid() != geteuid().as_raw() {
            return Err(INVALID);
        }
        Ok(FileState {
            identity: (metadata.dev(), metadata.ino()),
            links: metadata.nlink(),
            mode: metadata.mode(),
            len: metadata.len(),
            modified: metadata.modified().map_err(|_error| INVALID)?,
            changed: (metadata.ctime(), metadata.ctime_nsec()),
        })
    }

    fn open_output(path: &Path) -> Result<File> {
        open(
            path,
            OFlags::RDONLY | OFlags::NONBLOCK | OFlags::CLOEXEC | OFlags::NOFOLLOW,
            Mode::empty(),
        )
        .map(File::from)
        .map_err(|_error| INVALID)
    }

    pub(super) struct Promotion<'a> {
        source: File,
        alias: File,
        primary: &'a Path,
        alias_path: PathBuf,
        target_dir: &'a Path,
        original: FileState,
    }

    pub(super) fn inspect<'a>(
        plan: &'a Preparation,
        selected: &'a SelectedArtifact,
        started_ms: u64,
    ) -> Result<Promotion<'a>> {
        let primary = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        if !selected.cargo_bin_proven
            || selected.path.as_os_str() != primary.as_os_str()
            || started_ms == 0
            || u128::from(started_ms) > now_ms()?
        {
            return Err(INVALID);
        }
        preparation::check_chain(
            &plan.target_dir,
            selected
                .path
                .strip_prefix(&plan.target_dir)
                .map_err(|_error| INVALID)?,
        )
        .map_err(|_error| INVALID)?;
        let mut source = open_output(&selected.path)?;
        let original = state(&source)?;
        if original.links != 2
            || original.len < 8
            || original.len > u64::try_from(FILE_CAP).map_err(|_error| INVALID)?
        {
            return Err(INVALID);
        }
        if original
            .modified
            .duration_since(UNIX_EPOCH)
            .map_err(|_error| INVALID)?
            .as_millis()
            < u128::from(started_ms)
        {
            return Err(HarnessError::new("artifact_stale"));
        }
        let mut header = [0_u8; 8];
        source
            .read_exact(&mut header)
            .and_then(|()| source.rewind())
            .map_err(|_error| INVALID)?;
        if header.get(..4) != Some(b"\0asm".as_slice()) {
            return Err(INVALID);
        }
        let (alias_path, alias) = cargo_alias(plan, original)?;
        let result = Promotion {
            source,
            alias,
            primary: &selected.path,
            alias_path,
            target_dir: &plan.target_dir,
            original,
        };
        result.check()?;
        Ok(result)
    }

    fn cargo_alias(plan: &Preparation, original: FileState) -> Result<(PathBuf, File)> {
        let units = plan
            .target_dir
            .join("wasm32-wasip1/release/build/auctioneer-adapter-fastly");
        preparation::check_chain(
            &plan.target_dir,
            units
                .strip_prefix(&plan.target_dir)
                .map_err(|_error| INVALID)?,
        )
        .map_err(|_error| INVALID)?;
        let mut candidate = None;
        for (index, entry_result) in fs::read_dir(&units).map_err(|_error| INVALID)?.enumerate() {
            // Inspect at most the existing inventory ceiling of unit entries.
            // Each admitted unit has exactly one possible Cargo output alias.
            if index >= 10_000 {
                return Err(INVALID);
            }
            let entry = entry_result.map_err(|_error| INVALID)?;
            let entry_name = entry.file_name();
            if !entry_name
                .to_str()
                .is_some_and(|hash| preparation::hex(hash, 16))
            {
                continue;
            }
            let alias_path = entry.path().join("out/auctioneer_adapter_fastly.wasm");
            let metadata = match fs::symlink_metadata(&alias_path) {
                Ok(metadata) => metadata,
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                Err(_error) => return Err(INVALID),
            };
            // Shared mounts can report dirent inode hints in a different namespace from stat.
            if (metadata.dev(), metadata.ino()) != original.identity {
                continue;
            }
            if candidate.is_some() {
                return Err(INVALID);
            }
            preparation::check_chain(
                &plan.target_dir,
                alias_path
                    .strip_prefix(&plan.target_dir)
                    .map_err(|_error| INVALID)?,
            )
            .map_err(|_error| INVALID)?;
            let file = open_output(&alias_path)?;
            if state(&file)? != original {
                return Err(INVALID);
            }
            candidate = Some((alias_path, file));
        }
        candidate.ok_or(INVALID)
    }

    impl Promotion<'_> {
        fn check(&self) -> Result<()> {
            let root = fs::symlink_metadata(self.target_dir).map_err(|_error| INVALID)?;
            if root.uid() != geteuid().as_raw() || root.mode() & 0o7777 != 0o700 {
                return Err(INVALID);
            }
            for (path, held) in [
                (self.primary, &self.source),
                (self.alias_path.as_path(), &self.alias),
            ] {
                preparation::check_chain(
                    self.target_dir,
                    path.strip_prefix(self.target_dir)
                        .map_err(|_error| INVALID)?,
                )
                .map_err(|_error| INVALID)?;
                if state(held)? != self.original || state(&open_output(path)?)? != self.original {
                    return Err(INVALID);
                }
            }
            Ok(())
        }

        pub(super) fn commit(mut self) -> Result<String> {
            self.check()?;
            let mut snapshot =
                tempfile::NamedTempFile::new_in(self.primary.parent().ok_or(INVALID)?)
                    .map_err(|_error| HarnessError::new("output_io"))?;
            let digest = copy(&mut self.source, snapshot.as_file_mut(), self.original.len)?;
            snapshot
                .as_file()
                .set_times(FileTimes::new().set_modified(self.original.modified))
                .and_then(|()| snapshot.as_file().sync_all())
                .map_err(|_error| HarnessError::new("output_io"))?;
            let copied = state(snapshot.as_file())?;
            if copied.links != 1
                || copied.mode & 0o7777 != 0o600
                || copied.len != self.original.len
                || copied.modified != self.original.modified
                || copied.identity.0 != self.original.identity.0
                || copied.identity == self.original.identity
                || state(&open_output(snapshot.path())?)? != copied
            {
                return Err(INVALID);
            }
            // Defense in depth: no separate in-copy mutation control covers this recheck.
            self.check()?;
            // The producer owns an exclusive window: metadata cannot revoke other open writers.
            let owned = snapshot
                .persist(self.primary)
                .map_err(|_error| HarnessError::new("output_io"))?;
            let promoted = state(&owned)?;
            if promoted
                != (FileState {
                    changed: promoted.changed,
                    ..copied
                })
            {
                return Err(INVALID);
            }
            let retained = state(&self.alias)?;
            if retained
                != (FileState {
                    links: 1,
                    changed: retained.changed,
                    ..self.original
                })
                || state(&open_output(&self.alias_path)?)? != retained
            {
                return Err(INVALID);
            }
            Ok(digest)
        }
    }

    fn copy(source: &mut File, output: &mut File, expected: u64) -> Result<String> {
        let mut digest = Sha256::new();
        let mut bytes = 0_usize;
        let mut chunk = [0_u8; 8192];
        loop {
            let count = source.read(&mut chunk).map_err(|_error| INVALID)?;
            if count == 0 {
                break;
            }
            bytes = bytes.checked_add(count).ok_or(INVALID)?;
            if bytes > FILE_CAP || u64::try_from(bytes).map_err(|_error| INVALID)? > expected {
                return Err(INVALID);
            }
            let data = chunk.get(..count).ok_or(INVALID)?;
            output
                .write_all(data)
                .map_err(|_error| HarnessError::new("output_io"))?;
            digest.update(data);
        }
        if u64::try_from(bytes).map_err(|_error| INVALID)? != expected {
            return Err(INVALID);
        }
        Ok(hex::encode(digest.finalize()))
    }

    pub(super) fn normalize(
        plan: &Preparation,
        selected: &SelectedArtifact,
        started_ms: u64,
    ) -> Result<Option<String>> {
        if fs::symlink_metadata(&selected.path)
            .map_err(|_error| INVALID)?
            .nlink()
            == 1
        {
            return Ok(None);
        }
        inspect(plan, selected, started_ms)?.commit().map(Some)
    }
}

pub(super) async fn capture(
    preparation: &Preparation,
    lines: &str,
    started_ms: u64,
    supervisor: &process::Supervisor,
) -> Result<BuildReceipt> {
    preparation::verify_frozen_inputs(preparation, supervisor).await?;
    let selected = select_artifact(preparation, lines)?;
    #[cfg(unix)]
    let transferred = cargo_promotion::normalize(preparation, &selected, started_ms)?;
    let artifact = selected.path;
    let artifact_sha256 = io::file_digest(&artifact, FILE_CAP)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    #[cfg(unix)]
    if transferred.is_some_and(|digest| digest != artifact_sha256) {
        return Err(HarnessError::new("artifact_digest"));
    }
    let result = BuildReceipt {
        artifact,
        artifact_sha256,
        source_sha256: preparation.source_sha256.clone(),
        fixture_metadata_sha256: preparation.fixture_metadata_sha256.clone(),
        started_ms,
        target: preparation.target.clone(),
        profile: preparation.profile.clone(),
        build_features: preparation.build_features.clone(),
    };
    verify_artifact(preparation, &result, supervisor).await?;
    Ok(result)
}

pub(super) async fn verify_artifact(
    preparation: &Preparation,
    build: &BuildReceipt,
    supervisor: &process::Supervisor,
) -> Result<()> {
    preparation::verify_frozen_inputs(preparation, supervisor).await?;
    let expected_parent = preparation
        .target_dir
        .join(&preparation.target)
        .join(&preparation.profile);
    let selected = preparation::provider(&preparation.provider)?;
    if build.target != preparation.target
        || build.profile != preparation.profile
        || build.source_sha256 != preparation.source_sha256
        || build.fixture_metadata_sha256 != preparation.fixture_metadata_sha256
        || build.build_features != preparation.build_features
        || !build.artifact.is_absolute()
        || build.artifact.parent() != Some(expected_parent.as_path())
        || !preparation::hex(&build.artifact_sha256, 64)
        || build.started_ms == 0
        || u128::from(build.started_ms) > now_ms()?
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    preparation::check_features(selected, &build.build_features)?;
    let name = build
        .artifact
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or(HarnessError::new("artifact_identity"))?;
    if name != format!("auctioneer_adapter_{}.wasm", selected.name())
        && name != format!("auctioneer-adapter-{}.wasm", selected.name())
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    let metadata = fs::symlink_metadata(&build.artifact)
        .map_err(|_error| HarnessError::new("artifact_missing"))?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(HarnessError::new("artifact_identity"));
    }
    let relative = build
        .artifact
        .strip_prefix(&preparation.target_dir)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    preparation::check_chain(&preparation.target_dir, relative)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    let modified = metadata
        .modified()
        .and_then(|time| time.duration_since(UNIX_EPOCH).map_err(IoError::other))
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    if modified.as_millis() < u128::from(build.started_ms) {
        return Err(HarnessError::new("artifact_stale"));
    }
    let actual = io::file_digest(&build.artifact, FILE_CAP)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    if actual != build.artifact_sha256 {
        return Err(HarnessError::new("artifact_digest"));
    }
    let bytes = preparation::strict_file(&preparation.target_dir, relative, FILE_CAP)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    if bytes.len() < 8 || bytes.get(..4) != Some(b"\0asm".as_slice()) {
        return Err(HarnessError::new("artifact_identity"));
    }
    if io::sha256(&bytes) != build.artifact_sha256 {
        return Err(HarnessError::new("artifact_digest"));
    }
    preparation::verify_frozen_inputs(preparation, supervisor).await
}

fn now_ms() -> Result<u128> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|time| time.as_millis())
        .map_err(|_error| HarnessError::new("artifact_identity"))
}

pub async fn stage_spin(
    input: &Path,
    supervisor: &process::Supervisor,
) -> Result<serde_json::Value> {
    let request: StageSpinRequest = io::read_json(input, RECEIPT_CAP)?;
    spin(&request.preparation, &request.build, supervisor).await
}

pub(super) async fn spin(
    preparation: &Preparation,
    build: &BuildReceipt,
    supervisor: &process::Supervisor,
) -> Result<serde_json::Value> {
    if preparation.provider != "spin" {
        return Err(HarnessError::new("artifact_identity"));
    }
    verify_artifact(preparation, build, supervisor).await?;
    let mut manifest = preparation::parse_toml(&preparation::strict_file(
        &preparation.repo_root,
        Path::new("crates/auctioneer-adapter-spin/spin.toml"),
        INPUT_CAP,
    )?)?;
    if !manifest
        .get("trigger")
        .and_then(|value| value.get("http"))
        .and_then(toml::Value::as_array)
        .is_some_and(|triggers| {
            triggers.iter().any(|trigger| {
                trigger.get("component").and_then(toml::Value::as_str)
                    == Some("auctioneer-adapter-spin")
            })
        })
    {
        return Err(HarnessError::new("artifact_identity"));
    }
    let component = manifest
        .get_mut("component")
        .and_then(|value| value.get_mut("auctioneer-adapter-spin"))
        .and_then(toml::Value::as_table_mut)
        .ok_or(HarnessError::new("artifact_identity"))?;
    component.insert(
        "source".to_owned(),
        toml::Value::String("./auctioneer_adapter_spin.wasm".to_owned()),
    );
    component.remove("build");
    let encoded = preparation::encode_toml(&manifest)?;
    let root = preparation.workspace.join("spin-handoff");
    supervisor.check_active().await?;
    preparation::private_directory(&root)?;
    let artifact_relative = build
        .artifact
        .strip_prefix(&preparation.target_dir)
        .map_err(|_error| HarnessError::new("artifact_identity"))?;
    let artifact_bytes =
        preparation::strict_file(&preparation.target_dir, artifact_relative, FILE_CAP)?;
    if io::sha256(&artifact_bytes) != build.artifact_sha256 {
        return Err(HarnessError::new("artifact_digest"));
    }
    preparation::write_private(
        &root.join("auctioneer_adapter_spin.wasm"),
        &artifact_bytes,
        FILE_CAP,
    )?;
    preparation::write_private(&root.join("spin.toml"), &encoded, INPUT_CAP)?;
    verify_artifact(preparation, build, supervisor).await?;
    if io::sha256(&preparation::strict_file(
        &root,
        Path::new("auctioneer_adapter_spin.wasm"),
        FILE_CAP,
    )?) != build.artifact_sha256
        || preparation::strict_file(&root, Path::new("spin.toml"), INPUT_CAP)? != encoded
    {
        return Err(HarnessError::new("artifact_digest"));
    }
    Ok(
        serde_json::json!({ "manifest": root.join("spin.toml"), "artifact_sha256": build.artifact_sha256,
        "build_features": build.build_features, "manifest_sha256": io::sha256(&encoded), "profile": preparation.profile, "target": preparation.target }),
    )
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseAttestation {
    pub source_sha256: String,
    pub artifact_sha256: String,
    pub build_features: Vec<String>,
    pub package_sha256: String,
    pub app_cli_sha256: String,
    pub release_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReleaseMember {
    pub path: String,
    pub sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReleaseManifests {
    pub edgezero: ReleaseMember,
    pub adapter: ReleaseMember,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReleaseMetadata {
    pub format: u32,
    pub lifecycle_protocol: u32,
    pub source_revision: String,
    pub adapter: String,
    pub app_cli: ReleaseMember,
    pub package: ReleaseMember,
    pub manifests: ReleaseManifests,
}

impl ReleaseMetadata {
    pub(super) fn members(&self) -> [&ReleaseMember; 4] {
        [
            &self.app_cli,
            &self.package,
            &self.manifests.edgezero,
            &self.manifests.adapter,
        ]
    }

    pub(super) fn validate(&self, source_revision: &str, files: &BTreeSet<String>) -> Result<()> {
        let invalid = HarnessError::new("release_invalid");
        if self.format != 1
            || self.lifecycle_protocol != 1
            || self.adapter != "fastly"
            || self.source_revision != source_revision
        {
            return Err(invalid);
        }
        let mut expected = BTreeSet::from(["release.json".to_owned()]);
        for member in self.members() {
            release_path(Path::new("/release"), &member.path)?;
            if !preparation::hex(&member.sha256, 64) || !expected.insert(member.path.clone()) {
                return Err(invalid);
            }
        }
        if files != &expected {
            return Err(invalid);
        }
        Ok(())
    }
}

pub(super) fn release_path(root: &Path, relative: &str) -> Result<PathBuf> {
    if relative.is_empty()
        || relative.len() > 1024
        || relative.starts_with('/')
        || relative.split('/').count() > 8
        || !relative
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._/-".contains(&byte))
        || relative
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(HarnessError::new("release_invalid"));
    }
    Ok(root.join(relative))
}

fn release_files(root: &Path, prefix: &str, nodes: &mut usize) -> Result<BTreeSet<String>> {
    let mut files = BTreeSet::new();
    for entry in
        fs::read_dir(root.join(prefix)).map_err(|_error| HarnessError::new("release_invalid"))?
    {
        *nodes = nodes
            .checked_add(1)
            .ok_or(HarnessError::new("release_invalid"))?;
        if *nodes > 128 {
            return Err(HarnessError::new("release_invalid"));
        }
        let item = entry.map_err(|_error| HarnessError::new("release_invalid"))?;
        let basename = item
            .file_name()
            .into_string()
            .map_err(|_error| HarnessError::new("release_invalid"))?;
        let name = if prefix.is_empty() {
            basename
        } else {
            format!("{prefix}/{basename}")
        };
        let path = release_path(root, &name)?;
        let metadata =
            fs::symlink_metadata(path).map_err(|_error| HarnessError::new("release_invalid"))?;
        if metadata.file_type().is_symlink() {
            return Err(HarnessError::new("release_invalid"));
        }
        if metadata.is_dir() {
            let nested = release_files(root, &name, nodes)?;
            if nested.is_empty() {
                return Err(HarnessError::new("release_invalid"));
            }
            files.extend(nested);
        } else if metadata.is_file() {
            files.insert(name);
        } else {
            return Err(HarnessError::new("release_invalid"));
        }
        if files.len() > 5 {
            return Err(HarnessError::new("release_invalid"));
        }
    }
    Ok(files)
}

pub(super) fn verify_bundle(
    root: &Path,
    source_revision: &str,
) -> Result<(ReleaseMetadata, String)> {
    let canonical = preparation::canonical_directory(root, "release_invalid")?;
    if canonical != root {
        return Err(HarnessError::new("release_invalid"));
    }
    let bytes = preparation::strict_file(root, Path::new("release.json"), INPUT_CAP)?;
    let metadata: ReleaseMetadata =
        serde_json::from_slice(&bytes).map_err(|_error| HarnessError::new("release_invalid"))?;
    metadata.validate(source_revision, &release_files(root, "", &mut 0)?)?;
    for member in metadata.members() {
        preparation::check_chain(root, Path::new(&member.path))?;
        if io::file_digest(&root.join(&member.path), FILE_CAP)? != member.sha256 {
            return Err(HarnessError::new("release_invalid"));
        }
    }
    let application = preparation::parse_toml(&preparation::strict_file(
        root,
        Path::new(&metadata.manifests.edgezero.path),
        INPUT_CAP,
    )?)?;
    let adapters = application
        .get("adapters")
        .and_then(toml::Value::as_table)
        .ok_or(HarnessError::new("release_invalid"))?;
    let names: BTreeSet<_> = adapters
        .keys()
        .map(|name| name.to_ascii_lowercase())
        .collect();
    if names.len() != adapters.len()
        || adapters
            .get("fastly")
            .and_then(|value| value.get("adapter"))
            .and_then(|value| value.get("manifest"))
            .and_then(toml::Value::as_str)
            != Some(metadata.manifests.adapter.path.as_str())
    {
        return Err(HarnessError::new("release_invalid"));
    }
    preparation::parse_toml(&preparation::strict_file(
        root,
        Path::new(&metadata.manifests.adapter.path),
        INPUT_CAP,
    )?)?;
    Ok((metadata, io::sha256(&bytes)))
}

pub(super) async fn tar(
    supervisor: &process::Supervisor,
    archive: &Path,
    mode: &str,
    member: Option<&str>,
    cap: usize,
) -> Result<process::CommandOutput> {
    if !["-tzf", "-tvzf", "-xOzf"].contains(&mode) {
        return Err(HarnessError::new("release_invalid"));
    }
    let mut spec = process::ProcessSpec::new("/usr/bin/tar");
    spec.args = vec![OsString::from(mode), archive.as_os_str().to_owned()];
    if let Some(name) = member {
        release_path(Path::new("/package"), name)?;
        spec.args
            .extend([OsString::from("--"), OsString::from(name)]);
    }
    spec.timeout_ms = 10_000;
    spec.output_cap = cap;
    spec.env = preparation::tool_environment();
    let output = supervisor.run(spec).await?;
    if !output.summary.closed {
        return Err(HarnessError::new("release_invalid"));
    }
    Ok(output)
}

#[derive(Debug, Serialize)]
struct PackageReceipt {
    package_sha256: String,
    artifact_member: String,
    manifest_member: String,
    artifact_sha256: String,
    manifest_sha256: String,
    listing: process::ProcessSummary,
    artifact: process::ProcessSummary,
    manifest: process::ProcessSummary,
}

fn package_members(bytes: &[u8]) -> Result<(Vec<String>, String, String)> {
    let text = from_utf8(bytes).map_err(|_error| HarnessError::new("release_invalid"))?;
    let mut names = Vec::new();
    let mut unique = BTreeSet::new();
    let mut artifacts = Vec::new();
    let mut manifests = Vec::new();
    for name in text.lines() {
        if names.len() >= 128 {
            return Err(HarnessError::new("release_invalid"));
        }
        let normalized = name.strip_suffix('/').unwrap_or(name);
        release_path(Path::new("/package"), normalized)?;
        if !unique.insert(normalized.to_owned()) {
            return Err(HarnessError::new("release_invalid"));
        }
        if name == "bin/main.wasm" || name.ends_with("/bin/main.wasm") {
            artifacts.push(name.to_owned());
        }
        if name == "fastly.toml" || name.ends_with("/fastly.toml") {
            manifests.push(name.to_owned());
        }
        names.push(name.to_owned());
    }
    if artifacts.len() != 1 || manifests.len() != 1 {
        return Err(HarnessError::new("release_invalid"));
    }
    Ok((
        names,
        artifacts
            .pop()
            .ok_or(HarnessError::new("release_invalid"))?,
        manifests
            .pop()
            .ok_or(HarnessError::new("release_invalid"))?,
    ))
}

fn package_entry_types(
    bytes: &[u8],
    names: &[String],
    artifact_member: &str,
    manifest_member: &str,
) -> Result<()> {
    let text = from_utf8(bytes).map_err(|_error| HarnessError::new("release_invalid"))?;
    // Fastly TAR directory headers can omit the trailing slash. Type comes
    // from the verbose listing. Selected payloads must be regular leaves:
    // tar -xO can also emit descendant entries when selecting a member.
    if names.is_empty()
        || text.lines().count() != names.len()
        || names.iter().any(|name| {
            [artifact_member, manifest_member]
                .into_iter()
                .any(|selected| {
                    name.strip_prefix(selected)
                        .is_some_and(|suffix| suffix.starts_with('/'))
                })
        })
        || !text
            .lines()
            .zip(names)
            .all(|(line, name)| match line.as_bytes().first() {
                Some(b'd') => name != artifact_member && name != manifest_member,
                Some(b'-') => !name.ends_with('/'),
                _ => false,
            })
    {
        return Err(HarnessError::new("release_invalid"));
    }
    Ok(())
}

async fn verify_package(
    supervisor: &process::Supervisor,
    package: &Path,
    artifact_sha256: &str,
    manifest_sha256: &str,
) -> Result<PackageReceipt> {
    let digest = io::file_digest(package, FILE_CAP)?;
    let listing = tar(supervisor, package, "-tzf", None, INPUT_CAP).await?;
    let (names, artifact_member, manifest_member) = package_members(&listing.stdout)?;
    let verbose = tar(supervisor, package, "-tvzf", None, INPUT_CAP).await?;
    package_entry_types(&verbose.stdout, &names, &artifact_member, &manifest_member)?;
    let artifact = tar(
        supervisor,
        package,
        "-xOzf",
        Some(&artifact_member),
        FILE_CAP,
    )
    .await?;
    let manifest = tar(
        supervisor,
        package,
        "-xOzf",
        Some(&manifest_member),
        INPUT_CAP,
    )
    .await?;
    if io::sha256(&artifact.stdout) != artifact_sha256
        || io::sha256(&manifest.stdout) != manifest_sha256
        || io::file_digest(package, FILE_CAP)? != digest
    {
        return Err(HarnessError::new("release_invalid"));
    }
    Ok(PackageReceipt {
        package_sha256: digest,
        artifact_member,
        manifest_member,
        artifact_sha256: artifact_sha256.to_owned(),
        manifest_sha256: manifest_sha256.to_owned(),
        listing: listing.summary,
        artifact: artifact.summary,
        manifest: manifest.summary,
    })
}

pub async fn stage_fastly(
    input: &Path,
    supervisor: &process::Supervisor,
) -> Result<serde_json::Value> {
    let request: StageFastlyRequest = io::read_json(input, RECEIPT_CAP)?;
    fastly(
        &request.preparation,
        &request.build,
        &request.bundle_root,
        &request.attestation,
        supervisor,
    )
    .await
}

pub(super) async fn fastly(
    preparation: &Preparation,
    build: &BuildReceipt,
    bundle_root: &Path,
    attestation: &ReleaseAttestation,
    supervisor: &process::Supervisor,
) -> Result<serde_json::Value> {
    verify_artifact(preparation, build, supervisor).await?;
    if preparation.provider != "fastly"
        || attestation.source_sha256 != preparation.source_sha256
        || attestation.artifact_sha256 != build.artifact_sha256
        || attestation.build_features != preparation.build_features
    {
        return Err(HarnessError::new("release_identity"));
    }
    let bundle = preparation::canonical_directory(bundle_root, "release_invalid")?;
    let (metadata, release_sha256) = verify_bundle(&bundle, &preparation.auctioneer_commit)
        .map_err(|_error| HarnessError::new("release_invalid"))?;
    if attestation.package_sha256 != metadata.package.sha256
        || attestation.app_cli_sha256 != metadata.app_cli.sha256
        || attestation.release_sha256 != release_sha256
    {
        return Err(HarnessError::new("release_identity"));
    }
    // Inspect a private snapshot rather than repeatedly reopening an untrusted
    // package during tar listing/type/member checks. Never extract into source.
    let scratch = tempfile::Builder::new()
        .prefix("fastly-package-")
        .tempdir_in(&preparation.workspace)
        .map_err(|_error| HarnessError::new("output_io"))?;
    let package = scratch.path().join("package.tar.gz");
    let package_bytes =
        preparation::strict_file(&bundle, Path::new(&metadata.package.path), FILE_CAP)
            .map_err(|_error| HarnessError::new("release_invalid"))?;
    if io::sha256(&package_bytes) != metadata.package.sha256 {
        return Err(HarnessError::new("release_invalid"));
    }
    preparation::write_private(&package, &package_bytes, FILE_CAP)?;
    let package_receipt = verify_package(
        supervisor,
        &package,
        &build.artifact_sha256,
        &metadata.manifests.adapter.sha256,
    )
    .await
    .map_err(|_error| HarnessError::new("release_invalid"))?;
    let root = preparation.workspace.join("fastly-handoff");
    supervisor.check_active().await?;
    preparation::private_directory(&root)?;
    let mut members: BTreeMap<&str, &str> = metadata
        .members()
        .into_iter()
        .map(|member| (member.path.as_str(), member.sha256.as_str()))
        .collect();
    members.insert("release.json", &release_sha256);
    for (relative, expected) in members {
        supervisor.check_active().await?;
        let bytes = preparation::strict_file(&bundle, Path::new(relative), FILE_CAP)
            .map_err(|_error| HarnessError::new("release_invalid"))?;
        if io::sha256(&bytes) != expected {
            return Err(HarnessError::new("release_invalid"));
        }
        let dest = release_path(&root, relative)?;
        create_member_parents(&root, relative)?;
        preparation::write_private(&dest, &bytes, FILE_CAP)?;
    }
    let (_staged, staged_digest) = verify_bundle(&root, &preparation.auctioneer_commit)
        .map_err(|_error| HarnessError::new("release_invalid"))?;
    let (_original, original_digest) = verify_bundle(&bundle, &preparation.auctioneer_commit)
        .map_err(|_error| HarnessError::new("release_invalid"))?;
    if staged_digest != release_sha256 || original_digest != release_sha256 {
        return Err(HarnessError::new("release_invalid"));
    }
    verify_artifact(preparation, build, supervisor).await?;
    Ok(
        serde_json::json!({ "root": root, "sdk_verification": "required_at_deploy", "release_sha256": release_sha256,
        "artifact_sha256": build.artifact_sha256, "build_features": build.build_features, "package_receipt": package_receipt,
        "deploy_env": { "EDGEZERO_MANIFEST": release_path(&root, &metadata.manifests.edgezero.path)? },
        "deploy_args": ["deploy", "--adapter", "fastly", "--application-release", root.to_str().ok_or(HarnessError::new("release_invalid"))?, "--staging"] }),
    )
}

pub(super) fn create_member_parents(root: &Path, relative: &str) -> Result<()> {
    let path = release_path(root, relative)?;
    let parent = path.parent().ok_or(HarnessError::new("release_invalid"))?;
    let mut current = root.to_path_buf();
    for component in parent
        .strip_prefix(root)
        .map_err(|_error| HarnessError::new("release_invalid"))?
        .components()
    {
        current.push(component);
        match fs::symlink_metadata(&current) {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {
                preparation::private_directory(&current)?;
            }
            _ => return Err(HarnessError::new("release_invalid")),
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::{Value, json};
    use tar::EntryType;

    fn minimal_bundle() -> (tempfile::TempDir, PathBuf, ReleaseMetadata) {
        let directory = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(directory.path()).unwrap();
        for (name, bytes) in [
            ("auctioneer-cli", "synthetic CLI"),
            ("package.tar.gz", "synthetic package"),
            (
                "edgezero.toml",
                "[adapters.fastly.adapter]\nmanifest = 'fastly.toml'\n",
            ),
            ("fastly.toml", "name = 'synthetic'\n"),
        ] {
            fs::write(root.join(name), bytes).unwrap();
        }
        let member = |path: &str| ReleaseMember {
            path: path.to_owned(),
            sha256: io::file_digest(&root.join(path), FILE_CAP).unwrap(),
        };
        let metadata = ReleaseMetadata {
            format: 1,
            lifecycle_protocol: 1,
            source_revision: "a".repeat(40),
            adapter: "fastly".to_owned(),
            app_cli: member("auctioneer-cli"),
            package: member("package.tar.gz"),
            manifests: ReleaseManifests {
                edgezero: member("edgezero.toml"),
                adapter: member("fastly.toml"),
            },
        };
        fs::write(
            root.join("release.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        (directory, root, metadata)
    }

    #[test]
    fn extracted_bundle_checks_each_release_identity_without_archive_preflight() {
        let (_directory, root, metadata) = minimal_bundle();
        for (field, value) in [
            ("format", json!(2_u8)),
            ("lifecycle_protocol", json!(2_u8)),
            ("adapter", json!("spin")),
            ("source_revision", json!("b".repeat(40))),
        ] {
            let mut edited = serde_json::to_value(&metadata).unwrap();
            edited[field] = value;
            fs::write(
                root.join("release.json"),
                serde_json::to_vec(&edited).unwrap(),
            )
            .unwrap();
            assert_eq!(
                verify_bundle(&root, &metadata.source_revision).unwrap_err(),
                HarnessError::new("release_invalid"),
                "{field}"
            );
        }
        fs::write(
            root.join("release.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        assert_eq!(
            verify_bundle(&root, &metadata.source_revision)
                .unwrap()
                .0
                .source_revision,
            metadata.source_revision
        );
    }

    #[test]
    fn release_member_policy_requires_each_declared_name_and_no_undeclared_names() {
        let (_directory, _root, metadata) = minimal_bundle();
        let complete: BTreeSet<String> = [
            "release.json",
            "auctioneer-cli",
            "package.tar.gz",
            "edgezero.toml",
            "fastly.toml",
        ]
        .map(str::to_owned)
        .into();
        assert_eq!(
            metadata.validate(&metadata.source_revision, &complete),
            Ok(())
        );
        for name in &complete {
            let mut missing = complete.clone();
            assert!(missing.remove(name));
            assert_eq!(
                metadata.validate(&metadata.source_revision, &missing),
                Err(HarnessError::new("release_invalid")),
                "missing {name}"
            );
            missing.insert("undeclared".to_owned());
            assert_eq!(
                metadata.validate(&metadata.source_revision, &missing),
                Err(HarnessError::new("release_invalid")),
                "replaced {name}"
            );
        }
        let mut extra = complete;
        assert!(extra.insert("undeclared".to_owned()));
        assert_eq!(
            metadata.validate(&metadata.source_revision, &extra),
            Err(HarnessError::new("release_invalid"))
        );
    }

    #[test]
    fn release_member_policy_refuses_unsafe_paths_aliasing_and_invalid_digests() {
        let (_directory, _root, metadata) = minimal_bundle();
        let original = serde_json::to_value(&metadata).unwrap();
        let mut checked = 0_usize;
        for role in [
            "/app_cli",
            "/package",
            "/manifests/edgezero",
            "/manifests/adapter",
        ] {
            for (field, value) in [
                ("path", "../outside"),
                ("path", "release.json"),
                ("sha256", "not-a-digest"),
            ] {
                let mut edited = original.clone();
                *edited.pointer_mut(&format!("{role}/{field}")).unwrap() = json!(value);
                let changed: ReleaseMetadata = serde_json::from_value(edited).unwrap();
                // Matching the attacker's declared names must not authorize an
                // unsafe path, duplicate role, or malformed member digest.
                let mut files = BTreeSet::from(["release.json".to_owned()]);
                files.extend(changed.members().map(|member| member.path.clone()));
                assert_eq!(
                    changed.validate(&metadata.source_revision, &files),
                    Err(HarnessError::new("release_invalid")),
                    "{role}/{field} = {value}"
                );
                checked = checked.checked_add(1).unwrap();
            }
        }
        assert_eq!(checked, 12);
    }

    #[test]
    fn extracted_bundle_rejects_extra_files_without_archive_or_sdk_checks() {
        let (_directory, root, metadata) = minimal_bundle();
        assert_eq!(
            verify_bundle(&root, &metadata.source_revision)
                .unwrap()
                .0
                .adapter,
            "fastly"
        );
        fs::write(root.join("unexpected-sixth-member"), []).unwrap();
        assert_eq!(
            verify_bundle(&root, &metadata.source_revision).unwrap_err(),
            HarnessError::new("release_invalid")
        );
        fs::remove_file(root.join("unexpected-sixth-member")).unwrap();
        assert_eq!(
            verify_bundle(&root, &metadata.source_revision)
                .unwrap()
                .0
                .adapter,
            "fastly"
        );
    }

    #[test]
    fn extracted_walk_caps_regular_files_without_metadata_checks() {
        let directory = tempfile::tempdir().unwrap();
        for index in 0_usize..5 {
            fs::write(directory.path().join(format!("member-{index}")), []).unwrap();
        }
        assert_eq!(
            release_files(directory.path(), "", &mut 0).unwrap().len(),
            5
        );
        fs::write(directory.path().join("member-5"), []).unwrap();
        assert_eq!(
            release_files(directory.path(), "", &mut 0).unwrap_err(),
            HarnessError::new("release_invalid")
        );
    }

    #[test]
    fn extracted_walk_caps_cumulative_entries_independently_of_regular_files() {
        let directory = tempfile::tempdir().unwrap();
        fs::write(directory.path().join("member"), []).unwrap();
        for initial in [126_usize, 127, 128] {
            let mut nodes = initial;
            let result = release_files(directory.path(), "", &mut nodes).map(|files| files.len());
            assert_eq!(
                result,
                if initial <= 127 {
                    Ok(1)
                } else {
                    Err(HarnessError::new("release_invalid"))
                }
            );
            assert_eq!(nodes, initial + 1);
        }
    }

    fn messages(plan: &Preparation, artifact: &Path) -> Vec<Value> {
        let guest = plan.target_dir.join(&plan.target).join("release");
        let provider = plan.provider.as_str();
        vec![
            json!({"reason":"compiler-artifact",
                "target":{"name":"auctioneer_config_data","kind":["lib"],"crate_types":["lib"],
                    "src_path":plan.repo_root.join("crates/auctioneer-config-data/src/lib.rs")},
                "features":["test-harness-override"],
                "filenames":[guest.join("libauctioneer_config_data.rlib"),
                    guest.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rmeta")],
                "profile":{"opt_level":"3","debug_assertions":false,"test":false},"fresh":false}),
            json!({"reason":"compiler-artifact","target":{"name":format!("auctioneer_adapter_{provider}")},
                "features":[provider],"filenames":[artifact],"profile":{"opt_level":"3","debug_assertions":false,"test":false},"fresh":false}),
            json!({"reason":"build-finished","success":true}),
        ]
    }

    fn json_lines(rows: &[Value]) -> String {
        rows.iter()
            .map(|row| serde_json::to_string(row).unwrap())
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn artifact(plan: &Preparation) -> BuildReceipt {
        let parent = plan.target_dir.join(&plan.target).join(&plan.profile);
        fs::create_dir_all(&parent).unwrap();
        let file = parent.join(format!("auctioneer_adapter_{}.wasm", plan.provider));
        fs::write(&file, b"\0asm\x01\0\0\0").unwrap();
        BuildReceipt {
            artifact: file,
            artifact_sha256: io::sha256(b"\0asm\x01\0\0\0"),
            source_sha256: plan.source_sha256.clone(),
            fixture_metadata_sha256: plan.fixture_metadata_sha256.clone(),
            started_ms: 1,
            target: plan.target.clone(),
            profile: plan.profile.clone(),
            build_features: plan.build_features.clone(),
        }
    }

    #[test]
    fn cargo_message_parser_requires_bounded_complete_success_and_keeps_compiler_extensions() {
        cargo_messages(
            "{\"reason\":\"build-finished\",\"success\":true,\"future_compiler_field\":false}",
        )
        .unwrap();
        for source in [
            "",
            "SECRET_CANARY",
            "{}",
            "{\"reason\":\"build-finished\",\"success\":false}",
            "{\"reason\":\"build-finished\",\"success\":true}\n{\"reason\":\"compiler-artifact\"}",
        ] {
            assert_eq!(
                cargo_messages(source).unwrap_err(),
                HarnessError::new("artifact_identity")
            );
        }
        let mut too_many = "{\"reason\":\"compiler-artifact\"}\n".repeat(10_000);
        too_many.push_str("{\"reason\":\"build-finished\",\"success\":true}");
        assert_eq!(
            cargo_messages(&too_many).unwrap_err(),
            HarnessError::new("artifact_identity")
        );
        assert_eq!(
            cargo_messages(&" ".repeat((8 << 20) + 1)).unwrap_err(),
            HarnessError::new("artifact_identity")
        );
    }

    #[tokio::test]
    async fn compiler_artifact_selection_requires_exact_features_target_profile_and_emitted_file() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("spin", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip2/release/auctioneer_adapter_spin.wasm");
        let valid = messages(&plan, &artifact);
        assert_eq!(
            select_artifact(&plan, &json_lines(&valid)).unwrap().path,
            artifact
        );
        let mut checked = 0_usize;
        for (row, field, bad, code) in [
            (0_usize, "features", json!([]), "build_feature_missing"),
            (
                0,
                "features",
                json!(["test-harness-override", "insecure-bidders"]),
                "build_feature_missing",
            ),
            (
                0,
                "target",
                json!({"name":"wrong"}),
                "build_feature_missing",
            ),
            (1, "features", json!([]), "artifact_identity"),
            (
                1,
                "features",
                json!(["spin", "insecure-bidders"]),
                "artifact_identity",
            ),
            (1, "target", json!({"name":"wrong"}), "artifact_identity"),
            (
                1,
                "profile",
                json!({"opt_level":"s","debug_assertions":false,"test":false}),
                "artifact_identity",
            ),
            (
                1,
                "profile",
                json!({"opt_level":"3","debug_assertions":true,"test":false}),
                "artifact_identity",
            ),
            (
                1,
                "profile",
                json!({"opt_level":"3","debug_assertions":false,"test":true}),
                "artifact_identity",
            ),
            (1, "filenames", json!([]), "artifact_identity"),
            (
                1,
                "filenames",
                json!([artifact, artifact]),
                "artifact_identity",
            ),
            (1, "fresh", json!(true), "artifact_identity"),
            (2, "success", json!(false), "artifact_identity"),
        ] {
            let mut changed = valid.clone();
            assert_ne!(changed[row][field], bad, "{row}:{field}");
            changed[row][field] = bad;
            assert_eq!(
                select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                HarnessError::new(code),
                "{row}:{field}"
            );
            checked = checked.checked_add(1).unwrap();
        }
        let mut duplicated = valid.clone();
        duplicated.insert(1, valid[1].clone());
        assert_eq!(
            select_artifact(&plan, &json_lines(&duplicated)).unwrap_err(),
            HarnessError::new("artifact_identity")
        );
        assert_eq!(checked, 13);
        supervisor.cleanup().await.unwrap();
    }

    fn mixed_config_messages(plan: &Preparation, artifact: &Path) -> Vec<Value> {
        let mut rows = messages(plan, artifact);
        rows.insert(1, json!({
            "reason":"compiler-artifact",
            "target":{"name":"auctioneer_config_data","kind":["lib"],"crate_types":["lib"],
                "src_path":plan.repo_root.join("crates/auctioneer-config-data/src/lib.rs")},
            "features":[],
            "filenames":[
                plan.target_dir.join("release/build/auctioneer-config-data/2222222222222222/out/libauctioneer_config_data-2222222222222222.rlib"),
                plan.target_dir.join("release/build/auctioneer-config-data/2222222222222222/out/libauctioneer_config_data-2222222222222222.rmeta")
            ],
            "profile":{"opt_level":"0","debug_assertions":false,"test":false},"fresh":false
        }));
        rows[2]["target"] = json!({"name":format!("auctioneer-adapter-{}", plan.provider),"kind":["bin"],"crate_types":["bin"]});
        rows
    }

    #[tokio::test]
    async fn current_config_units_accept_promoted_or_isolated_guest_libraries() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        let mut rows = mixed_config_messages(&plan, &artifact);
        assert_eq!(
            select_artifact(&plan, &json_lines(&rows)).unwrap().path,
            artifact
        );
        rows[0]["filenames"][0] = json!(plan.target_dir.join("wasm32-wasip1/release/build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rlib"));
        assert_eq!(
            select_artifact(&plan, &json_lines(&rows)).unwrap().path,
            artifact
        );
        let valid = rows;
        let mut checked = 0_u32;
        for row in [0_usize, 1] {
            for (from, to) in [
                ("/auctioneer-config-data/", "/foreign/"),
                ("/out/", "/wrong/"),
                ("/out/", "/./out/"),
                ("/out/", "/out/../out/"),
                ("/release/", "/debug/"),
                ("/out/libauctioneer_config_data-", "/out/libforeign-"),
            ] {
                let mut changed = valid.clone();
                for file in changed[row]["filenames"].as_array_mut().unwrap() {
                    let before = file.as_str().unwrap();
                    let after = before.replace(from, to);
                    assert_ne!(before, after);
                    *file = json!(after);
                }
                assert_eq!(
                    select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                    HarnessError::new("artifact_identity")
                );
                checked = checked.checked_add(1).unwrap();
            }
            let hash = if row == 0 {
                "1111111111111111"
            } else {
                "2222222222222222"
            };
            for needle in [format!("/{hash}/"), format!("-{hash}.")] {
                let mut changed = valid.clone();
                for file in changed[row]["filenames"].as_array_mut().unwrap() {
                    *file = json!(
                        file.as_str()
                            .unwrap()
                            .replace(&needle, &needle.replace(hash, "3333333333333333"))
                    );
                }
                assert_eq!(
                    select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                    HarnessError::new("artifact_identity")
                );
                checked = checked.checked_add(1).unwrap();
            }
        }
        for row in [0_usize, 1] {
            let mut changed = valid.clone();
            let hash = if row == 0 {
                "1111111111111111"
            } else {
                "2222222222222222"
            };
            let parent = if row == 0 {
                plan.target_dir.join("wasm32-wasip1/release")
            } else {
                plan.target_dir.join("release")
            };
            changed[row]["filenames"] = json!([
                if row == 0 {
                    parent.join("libauctioneer_config_data.rlib")
                } else {
                    parent.join(format!("deps/libauctioneer_config_data-{hash}.rlib"))
                },
                parent.join(format!("deps/libauctioneer_config_data-{hash}.rmeta"))
            ]);
            assert_eq!(
                select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                HarnessError::new("artifact_identity")
            );
        }
        assert_eq!(checked, 16);
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn mixed_config_library_units_keep_the_guest_override_proof() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        let rows = mixed_config_messages(&plan, &artifact);
        assert_eq!(rows[0]["features"], json!(["test-harness-override"]));
        assert_eq!(rows[1]["features"], json!([]));
        assert_eq!(
            select_artifact(&plan, &json_lines(&rows)).unwrap().path,
            artifact
        );
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn host_config_library_cannot_replace_the_guest_unit() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        for host_features in [json!([]), json!(["test-harness-override"])] {
            let mut rows = mixed_config_messages(&plan, &artifact);
            assert_eq!(rows[0]["target"]["name"], "auctioneer_config_data");
            assert_eq!(rows[0]["features"], json!(["test-harness-override"]));
            select_artifact(&plan, &json_lines(&rows)).unwrap();
            let removed = rows.remove(0);
            assert_eq!(removed["features"], json!(["test-harness-override"]));
            assert_eq!(removed["target"]["name"], "auctioneer_config_data");
            rows[0]["features"] = host_features;
            assert_eq!(
                select_artifact(&plan, &json_lines(&rows)).unwrap_err(),
                HarnessError::new("build_feature_missing")
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn host_config_library_cannot_hide_invalid_guest_features() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        for guest_features in [
            json!([]),
            json!(["test-harness-override", "insecure-bidders"]),
        ] {
            for host_features in [json!([]), json!(["test-harness-override"])] {
                let mut rows = mixed_config_messages(&plan, &artifact);
                assert_eq!(rows[0]["features"], json!(["test-harness-override"]));
                assert_ne!(rows[0]["features"], guest_features);
                rows[0]["features"] = guest_features.clone();
                rows[1]["features"] = host_features;
                assert_eq!(
                    select_artifact(&plan, &json_lines(&rows)).unwrap_err(),
                    HarnessError::new("build_feature_missing")
                );
            }
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn host_config_library_features_are_closed_without_becoming_guest_proof() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        for features in [json!([]), json!(["test-harness-override"])] {
            let mut rows = mixed_config_messages(&plan, &artifact);
            assert_eq!(rows[0]["features"], json!(["test-harness-override"]));
            rows[1]["features"] = features;
            assert_eq!(
                select_artifact(&plan, &json_lines(&rows)).unwrap().path,
                artifact
            );
        }
        for features in [
            json!(["insecure-bidders"]),
            json!(["test-harness-override", "insecure-bidders"]),
            json!(["unexpected-feature"]),
        ] {
            let mut rows = mixed_config_messages(&plan, &artifact);
            assert_eq!(rows[1]["features"], json!([]));
            rows[1]["features"] = features;
            assert_eq!(
                select_artifact(&plan, &json_lines(&rows)).unwrap_err(),
                HarnessError::new("build_feature_missing")
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn config_library_outputs_reject_missing_extra_duplicate_and_mixed_files() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let guest = plan.target_dir.join("wasm32-wasip1/release");
        let host = plan
            .target_dir
            .join("release/build/auctioneer-config-data/2222222222222222/out");
        let artifact = guest.join("auctioneer-adapter-fastly.wasm");
        let valid = mixed_config_messages(&plan, &artifact);
        assert_eq!(
            select_artifact(&plan, &json_lines(&valid)).unwrap().path,
            artifact
        );
        for (row, filenames) in [
            (0_usize, json!([])),
            (0, json!([guest.join("libauctioneer_config_data.rlib")])),
            (
                0,
                json!([
                    guest.join("libauctioneer_config_data.rlib"),
                    guest.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-not-a-hash.rmeta")
                ]),
            ),
            (
                0,
                json!([
                    guest.join("libauctioneer_config_data.rlib"),
                    guest.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rmeta"),
                    guest.join("unrecognized.txt")
                ]),
            ),
            (
                0,
                json!([
                    guest.join("libauctioneer_config_data.rlib"),
                    guest.join("libauctioneer_config_data.rlib"),
                    guest.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rmeta")
                ]),
            ),
            (
                0,
                json!([
                    guest.join("libauctioneer_config_data.rlib"),
                    host.join("libauctioneer_config_data-2222222222222222.rmeta")
                ]),
            ),
            (
                1,
                json!([
                    host.join("libauctioneer_config_data-2222222222222222.rlib"),
                    guest.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rmeta")
                ]),
            ),
            (
                1,
                json!([
                    host.join("libauctioneer_config_data-2222222222222222.rlib"),
                    host.join("libauctioneer_config_data-3333333333333333.rmeta")
                ]),
            ),
        ] {
            let mut changed = valid.clone();
            assert_ne!(changed[row]["filenames"], filenames);
            changed[row]["filenames"] = filenames;
            assert_eq!(
                select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                HarnessError::new("artifact_identity")
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn config_library_paths_reject_other_targets_profiles_and_lexical_aliases() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        let valid = mixed_config_messages(&plan, &artifact);
        for parent in [
            plan.target_dir.join("wasm32-wasip2/release"),
            plan.target_dir.join("wasm32-wasip1/debug"),
            plan.target_dir.join("wasm32-wasip1/release/../release"),
            plan.target_dir.join("wasm32-wasip1/release/./"),
            PathBuf::from("wasm32-wasip1/release"),
            PathBuf::from("/unowned/wasm32-wasip1/release"),
        ] {
            let mut changed = valid.clone();
            let filenames = json!([
                parent.join("libauctioneer_config_data.rlib"),
                parent.join("build/auctioneer-config-data/1111111111111111/out/libauctioneer_config_data-1111111111111111.rmeta")
            ]);
            assert_ne!(changed[0]["filenames"], filenames);
            changed[0]["filenames"] = filenames;
            assert_eq!(
                select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                HarnessError::new("artifact_identity")
            );
        }
        let mut wrong_host = valid;
        wrong_host[1]["filenames"][0] = json!(
            plan.target_dir
                .join("release/libauctioneer_config_data-2222222222222222.rlib")
        );
        assert_eq!(
            select_artifact(&plan, &json_lines(&wrong_host)).unwrap_err(),
            HarnessError::new("artifact_identity")
        );
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn config_library_identity_and_compile_profiles_are_bound_to_preparation() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let artifact = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        let valid = mixed_config_messages(&plan, &artifact);
        for (row, section, field, bad) in [
            (0_usize, "target", "kind", json!(["custom-build"])),
            (0, "target", "crate_types", json!(["cdylib"])),
            (
                0,
                "target",
                "src_path",
                json!("/other/crates/auctioneer-config-data/src/lib.rs"),
            ),
            (
                1,
                "target",
                "src_path",
                json!(plan.repo_root.join("crates/other/src/lib.rs")),
            ),
            (0, "profile", "opt_level", json!("0")),
            (1, "profile", "opt_level", json!("3")),
            (0, "profile", "debug_assertions", json!(true)),
            (1, "profile", "test", json!(true)),
        ] {
            let mut changed = valid.clone();
            assert_ne!(changed[row][section][field], bad);
            changed[row][section][field] = bad;
            assert_eq!(
                select_artifact(&plan, &json_lines(&changed)).unwrap_err(),
                HarnessError::new("artifact_identity")
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_keeps_unrelated_valid_name_with_other_inode() {
        use std::os::unix::fs::MetadataExt as _;
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let (primary, alias, rows) = promoted_fastly_bin(&plan);
        let unrelated = alias
            .parent()
            .unwrap()
            .join("auctioneer_adapter_fastly-fedcba9876543210.wasm");
        assert!(!unrelated.exists());
        fs::write(&unrelated, b"unrelated output").unwrap();
        assert!(unrelated.is_file());
        let metadata = fs::symlink_metadata(&unrelated).unwrap();
        let primary_metadata = fs::symlink_metadata(&primary).unwrap();
        assert_eq!(metadata.dev(), primary_metadata.dev());
        assert_ne!(metadata.ino(), primary_metadata.ino());
        assert_eq!(metadata.nlink(), 1);
        let before = promoted_output_state(&[&unrelated]);
        let captured = capture(&plan, &json_lines(&rows), 1, &supervisor)
            .await
            .unwrap();
        assert_eq!(captured.artifact, primary);
        assert_eq!(captured.artifact_sha256, io::sha256(b"\0asm\x01\0\0\0"));
        assert_eq!(fs::metadata(&primary).unwrap().nlink(), 1);
        assert_eq!(fs::metadata(&alias).unwrap().nlink(), 1);
        assert_eq!(promoted_output_state(&[&unrelated]), before);
        assert_eq!(fs::metadata(&unrelated).unwrap().uid(), metadata.uid());
        assert_eq!(fs::read(&unrelated).unwrap(), b"unrelated output");
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_rechecks_changed_content_and_replaced_primary() {
        use std::fs::FileTimes;
        use std::io::Write as _;
        use std::os::unix::fs::MetadataExt as _;
        use std::thread::sleep;
        use std::time::{Duration, Instant};
        let supervisor = process::Supervisor::new();
        for mutation in ["content", "identity"] {
            let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
            let (primary, alias, rows) = promoted_fastly_bin(&plan);
            let original = fs::metadata(&primary).unwrap();
            assert_eq!(original.nlink(), 2);
            let selected = select_artifact(&plan, &json_lines(&rows)).unwrap();
            let staged = cargo_promotion::inspect(&plan, &selected, 1).unwrap();
            if mutation == "content" {
                let mut writer = fs::OpenOptions::new().write(true).open(&primary).unwrap();
                writer.write_all(b"\0asm\x01\0\0\x01").unwrap();
                writer
                    .set_times(FileTimes::new().set_modified(original.modified().unwrap()))
                    .unwrap();
                let deadline = Instant::now().checked_add(Duration::from_secs(2)).unwrap();
                let mut changed = fs::metadata(&primary).unwrap();
                while (changed.ctime(), changed.ctime_nsec())
                    == (original.ctime(), original.ctime_nsec())
                {
                    assert!(Instant::now() < deadline, "filesystem ctime did not change");
                    sleep(Duration::from_millis(1));
                    writer
                        .set_times(FileTimes::new().set_modified(original.modified().unwrap()))
                        .unwrap();
                    changed = fs::metadata(&primary).unwrap();
                }
                assert!(
                    Instant::now() < deadline,
                    "filesystem ctime deadline elapsed"
                );
                assert_eq!(changed.ino(), original.ino());
                assert_eq!(changed.len(), original.len());
                assert_eq!(changed.modified().unwrap(), original.modified().unwrap());
                assert_ne!(
                    (changed.ctime(), changed.ctime_nsec()),
                    (original.ctime(), original.ctime_nsec())
                );
                let changed_bytes = fs::read(&primary).unwrap();
                assert_eq!(changed_bytes, b"\0asm\x01\0\0\x01");
                assert_ne!(changed_bytes, b"\0asm\x01\0\0\0");
                assert_eq!(changed_bytes.get(..4), Some(b"\0asm".as_slice()));
            } else {
                let mut replacement =
                    tempfile::NamedTempFile::new_in(primary.parent().unwrap()).unwrap();
                replacement.write_all(b"\0asm\x01\0\0\0").unwrap();
                replacement
                    .as_file()
                    .set_permissions(original.permissions())
                    .unwrap();
                replacement
                    .as_file()
                    .set_times(FileTimes::new().set_modified(original.modified().unwrap()))
                    .unwrap();
                replacement.persist(&primary).unwrap();
                assert_ne!(fs::metadata(&primary).unwrap().ino(), original.ino());
                assert_eq!(fs::metadata(&alias).unwrap().ino(), original.ino());
                assert_eq!(fs::read(&primary).unwrap(), b"\0asm\x01\0\0\0");
            }
            let before = promoted_output_state(&[&primary, &alias]);
            let names = || {
                fs::read_dir(primary.parent().unwrap())
                    .unwrap()
                    .map(|entry| entry.unwrap().file_name())
                    .collect::<BTreeSet<_>>()
            };
            let entries = names();
            assert_eq!(
                staged.commit().unwrap_err(),
                HarnessError::new("artifact_identity")
            );
            assert_eq!(
                promoted_output_state(&[&primary, &alias]),
                before,
                "{mutation}"
            );
            assert_eq!(names(), entries, "no temporary output after {mutation}");
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_refuses_invalid_header_size_and_start_before_transfer() {
        use std::os::unix::fs::MetadataExt as _;
        let supervisor = process::Supervisor::new();
        for mutation in ["header", "size", "zero_start", "future_start"] {
            let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
            let (primary, alias, rows) = promoted_fastly_bin(&plan);
            if mutation == "header" {
                fs::write(&primary, b"NOT_WASM").unwrap();
                assert_eq!(fs::read(&primary).unwrap(), b"NOT_WASM");
            } else if mutation == "size" {
                let oversized = 0x0800_0001_u64;
                fs::OpenOptions::new()
                    .write(true)
                    .open(&primary)
                    .unwrap()
                    .set_len(oversized)
                    .unwrap();
                assert_eq!(fs::metadata(&primary).unwrap().len(), oversized);
            } else {
                assert!(matches!(mutation, "zero_start" | "future_start"));
            }
            let facts = |path: &Path| {
                let metadata = fs::symlink_metadata(path).unwrap();
                assert_eq!(metadata.nlink(), 2);
                (
                    metadata.dev(),
                    metadata.ino(),
                    metadata.len(),
                    metadata.mtime(),
                    metadata.mtime_nsec(),
                    metadata.ctime(),
                    metadata.ctime_nsec(),
                )
            };
            let before = (facts(&primary), facts(&alias));
            let names = || {
                fs::read_dir(primary.parent().unwrap())
                    .unwrap()
                    .map(|entry| entry.unwrap().file_name())
                    .collect::<BTreeSet<_>>()
            };
            let entries = names();
            let started_ms = match mutation {
                "zero_start" => 0,
                "future_start" => u64::MAX,
                _ => 1,
            };
            assert_eq!(
                capture(&plan, &json_lines(&rows), started_ms, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity"),
                "{mutation}"
            );
            assert_eq!((facts(&primary), facts(&alias)), before, "{mutation}");
            assert_eq!(names(), entries, "no snapshot before {mutation} refusal");
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn isolated_promotion_refuses_other_units_packages_legacy_paths_and_directory_links() {
        use std::os::unix::fs::symlink;
        let supervisor = process::Supervisor::new();
        for mutation in [
            "invalid_unit",
            "package",
            "legacy",
            "unit_link",
            "output_link",
        ] {
            let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
            let (primary, alias, rows) = promoted_fastly_bin(&plan);
            let selected = select_artifact(&plan, &json_lines(&rows)).unwrap();
            drop(cargo_promotion::inspect(&plan, &selected, 1).unwrap());
            let output = alias.parent().unwrap();
            let unit = output.parent().unwrap();
            let package = unit.parent().unwrap();
            let retained = match mutation {
                "invalid_unit" => {
                    let moved = package.join("not-a-unit-hash");
                    fs::rename(unit, &moved).unwrap();
                    moved.join("out").join(alias.file_name().unwrap())
                }
                "package" => {
                    let moved = package.parent().unwrap().join("foreign-package");
                    fs::rename(package, &moved).unwrap();
                    moved
                        .join("0123456789abcdef/out")
                        .join(alias.file_name().unwrap())
                }
                "legacy" => {
                    let moved = primary
                        .parent()
                        .unwrap()
                        .join("deps/auctioneer_adapter_fastly-0123456789abcdef.wasm");
                    fs::create_dir_all(moved.parent().unwrap()).unwrap();
                    fs::rename(&alias, &moved).unwrap();
                    moved
                }
                "unit_link" => {
                    let moved = package.join("held-unit");
                    fs::rename(unit, &moved).unwrap();
                    symlink(&moved, unit).unwrap();
                    moved.join("out").join(alias.file_name().unwrap())
                }
                _ => {
                    assert_eq!(mutation, "output_link");
                    let moved = unit.join("held-output");
                    fs::rename(output, &moved).unwrap();
                    symlink(&moved, output).unwrap();
                    moved.join(alias.file_name().unwrap())
                }
            };
            let before = promoted_output_state(&[&primary, &retained]);
            assert_eq!(
                capture(&plan, &json_lines(&rows), 1, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity"),
                "{mutation}"
            );
            assert_eq!(
                promoted_output_state(&[&primary, &retained]),
                before,
                "{mutation}"
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn isolated_promotion_keeps_the_existing_unit_inventory_ceiling() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let (_primary, alias, rows) = promoted_fastly_bin(&plan);
        let units = alias.parent().unwrap().parent().unwrap().parent().unwrap();
        for index in 0..9_999_u32 {
            fs::create_dir_all(units.join(format!("{index:016x}"))).unwrap();
        }
        let selected = select_artifact(&plan, &json_lines(&rows)).unwrap();
        drop(cargo_promotion::inspect(&plan, &selected, 1).unwrap());
        fs::create_dir_all(units.join("000000000000ffff")).unwrap();
        assert!(matches!(
            cargo_promotion::inspect(&plan, &selected, 1),
            Err(HarnessError {
                code: "artifact_identity",
                ..
            })
        ));
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_refuses_malformed_same_inode_alias_names() {
        use std::os::unix::fs::MetadataExt as _;
        let supervisor = process::Supervisor::new();
        for name in [
            "auctioneer_adapter_fastly-0123456789abcdef.wasm",
            "auctioneer_adapter_fastly.wat",
            "auctioneer_adapter_fastly-0123456789abcdeG.wasm",
            "auctioneer_adapter_fastly-0123456789abcde.wasm",
            "auctioneer_adapter_fastly-0123456789abcdef.wat",
        ] {
            let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
            let (primary, alias, rows) = promoted_fastly_bin(&plan);
            assert!(alias.is_file());
            assert_eq!(fs::metadata(&primary).unwrap().nlink(), 2);
            let malformed = alias.parent().unwrap().join(name);
            fs::rename(&alias, &malformed).unwrap();
            assert!(!alias.exists());
            assert_eq!(
                fs::metadata(&malformed).unwrap().ino(),
                fs::metadata(&primary).unwrap().ino()
            );
            let before = promoted_output_state(&[&primary, &malformed]);
            assert_eq!(
                capture(&plan, &json_lines(&rows), 1, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity"),
                "{name}"
            );
            assert_eq!(
                promoted_output_state(&[&primary, &malformed]),
                before,
                "{name}"
            );
            assert!(!alias.exists());
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    fn promoted_fastly_bin(plan: &Preparation) -> (PathBuf, PathBuf, Vec<Value>) {
        let build = artifact(plan);
        let primary = plan
            .target_dir
            .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
        fs::rename(&build.artifact, &primary).unwrap();
        let alias = plan
            .target_dir
            .join("wasm32-wasip1/release/build/auctioneer-adapter-fastly/0123456789abcdef/out/auctioneer_adapter_fastly.wasm");
        fs::create_dir_all(alias.parent().unwrap()).unwrap();
        fs::hard_link(&primary, &alias).unwrap();
        let mut rows = mixed_config_messages(plan, &primary);
        rows[2]["target"] = json!({
            "name":"auctioneer-adapter-fastly","kind":["bin"],"crate_types":["bin"],
            "src_path":plan.repo_root.join("crates/auctioneer-adapter-fastly/src/main.rs")
        });
        (primary, alias, rows)
    }

    #[cfg(unix)]
    fn promoted_output_state(paths: &[&Path]) -> Vec<Value> {
        use std::os::unix::fs::MetadataExt as _;
        paths
            .iter()
            .map(|path| {
                let metadata = fs::symlink_metadata(path).unwrap();
                json!({"path":path,"device":metadata.dev(),"inode":metadata.ino(),
                "links":metadata.nlink(),"bytes":metadata.len(),"mode":metadata.mode(),
                "mtime":metadata.mtime(),"mtime_ns":metadata.mtime_nsec(),
                "ctime":metadata.ctime(),"ctime_ns":metadata.ctime_nsec(),
                "sha256":io::sha256(&fs::read(path).unwrap())})
            })
            .collect()
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_preserves_bytes_mtime_and_the_isolated_alias() {
        use std::os::unix::fs::MetadataExt as _;
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let (primary, alias, rows) = promoted_fastly_bin(&plan);
        let original = fs::symlink_metadata(&primary).unwrap();
        let original_alias = fs::symlink_metadata(&alias).unwrap();
        assert_eq!(original.nlink(), 2);
        assert_eq!(
            (original.dev(), original.ino()),
            (original_alias.dev(), original_alias.ino())
        );
        assert_eq!(fs::read(&primary).unwrap(), b"\0asm\x01\0\0\0");
        let captured = capture(&plan, &json_lines(&rows), 1, &supervisor)
            .await
            .unwrap();
        assert_eq!(captured.artifact, primary);
        assert_eq!(captured.artifact_sha256, io::sha256(b"\0asm\x01\0\0\0"));
        let owned = fs::symlink_metadata(&primary).unwrap();
        let retained = fs::symlink_metadata(&alias).unwrap();
        assert_eq!(owned.nlink(), 1);
        assert_eq!(owned.dev(), original.dev());
        assert_ne!(owned.ino(), original.ino());
        assert_eq!(owned.modified().unwrap(), original.modified().unwrap());
        assert_eq!(
            (retained.dev(), retained.ino()),
            (original.dev(), original.ino())
        );
        assert_eq!(retained.nlink(), 1);
        assert_eq!(retained.modified().unwrap(), original.modified().unwrap());
        assert_eq!(fs::read(&primary).unwrap(), b"\0asm\x01\0\0\0");
        assert_eq!(fs::read(&alias).unwrap(), b"\0asm\x01\0\0\0");
        verify_artifact(&plan, &captured, &supervisor)
            .await
            .unwrap();
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_refuses_the_stale_original_without_replacement() {
        use std::fs::{File, FileTimes};
        use std::os::unix::fs::MetadataExt as _;
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let (primary, alias, rows) = promoted_fastly_bin(&plan);
        File::options()
            .write(true)
            .open(&primary)
            .unwrap()
            .set_times(FileTimes::new().set_modified(UNIX_EPOCH))
            .unwrap();
        assert_eq!(
            fs::metadata(&primary).unwrap().modified().unwrap(),
            UNIX_EPOCH
        );
        assert_eq!(fs::metadata(&primary).unwrap().nlink(), 2);
        let before = promoted_output_state(&[&primary, &alias]);
        assert_eq!(
            capture(&plan, &json_lines(&rows), 1, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("artifact_stale")
        );
        assert_eq!(promoted_output_state(&[&primary, &alias]), before);
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_refuses_external_third_and_unknown_links() {
        use std::os::unix::fs::{MetadataExt as _, symlink};
        let supervisor = process::Supervisor::new();
        for mutation in ["external", "third", "unknown", "symlink"] {
            let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
            let (primary, alias, rows) = promoted_fastly_bin(&plan);
            assert_eq!(fs::metadata(&primary).unwrap().nlink(), 2);
            assert!(alias.is_file());
            let outside = tempfile::tempdir().unwrap();
            let additional = if mutation == "unknown" {
                alias
                    .parent()
                    .unwrap()
                    .join("unrelated-0123456789abcdef.wasm")
            } else {
                outside.path().join("external.wasm")
            };
            if mutation != "third" {
                fs::remove_file(&alias).unwrap();
                assert!(!alias.exists());
            }
            fs::hard_link(&primary, &additional).unwrap();
            if mutation == "symlink" {
                symlink(&additional, &alias).unwrap();
                assert!(
                    fs::symlink_metadata(&alias)
                        .unwrap()
                        .file_type()
                        .is_symlink()
                );
            }
            assert_eq!(
                fs::metadata(&primary).unwrap().nlink(),
                if mutation == "third" { 3 } else { 2 }
            );
            let mut paths = vec![primary.as_path(), additional.as_path()];
            if mutation == "third" || mutation == "symlink" {
                paths.push(&alias);
            }
            let before = promoted_output_state(&paths);
            assert_eq!(
                capture(&plan, &json_lines(&rows), 1, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity"),
                "{mutation}"
            );
            assert_eq!(promoted_output_state(&paths), before, "{mutation}");
            if mutation == "external" || mutation == "unknown" {
                assert!(!alias.exists());
            }
        }
        supervisor.cleanup().await.unwrap();
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn capture_cargo_bin_promotion_requires_exact_path_profile_features_and_bin_proof() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("fastly", &supervisor).await;
        let (primary, alias, rows) = promoted_fastly_bin(&plan);
        let before = promoted_output_state(&[&primary, &alias]);
        for mutation in [
            "path",
            "profile",
            "features",
            "kind",
            "crate_types",
            "source",
            "missing_fresh",
        ] {
            let mut changed = rows.clone();
            match mutation {
                "path" => {
                    let lexical_alias = plan
                        .target_dir
                        .join("wasm32-wasip1/release/./auctioneer-adapter-fastly.wasm");
                    assert_ne!(lexical_alias.as_os_str(), primary.as_os_str());
                    assert_eq!(fs::read(&lexical_alias).unwrap(), b"\0asm\x01\0\0\0");
                    changed[2]["filenames"] = json!([lexical_alias]);
                }
                "profile" => changed[2]["profile"]["opt_level"] = json!("0"),
                "features" => changed[2]["features"] = json!(["fastly", "insecure-bidders"]),
                "kind" => changed[2]["target"]["kind"] = json!(["lib"]),
                "crate_types" => changed[2]["target"]["crate_types"] = json!(["lib"]),
                "source" => {
                    changed[2]["target"]["src_path"] =
                        json!(plan.repo_root.join("crates/other/src/main.rs"));
                }
                _ => {
                    assert_eq!(mutation, "missing_fresh");
                    changed[2].as_object_mut().unwrap().remove("fresh").unwrap();
                }
            }
            assert_ne!(changed, rows);
            assert_eq!(
                capture(&plan, &json_lines(&changed), 1, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity"),
                "{mutation}"
            );
            assert_eq!(
                promoted_output_state(&[&primary, &alias]),
                before,
                "{mutation}"
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn capture_accepts_only_exact_compiler_features_target_profile_and_emitted_file() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("spin", &supervisor).await;
        let build = artifact(&plan);
        let valid = mixed_config_messages(&plan, &build.artifact);
        let capture_input = plan.workspace.join("capture-input.json");
        io::write_json(
            &capture_input,
            &json!({"preparation":plan,"cargo_json_lines":json_lines(&valid),"started_ms":1_u64}),
            RECEIPT_CAP,
        )
        .unwrap();
        let captured: BuildReceipt =
            serde_json::from_value(capture_build(&capture_input, &supervisor).await.unwrap())
                .unwrap();
        assert_eq!(captured.artifact, build.artifact);
        assert_eq!(captured.artifact_sha256, build.artifact_sha256);
        let mut changed = valid.clone();
        changed[0]["features"] = json!([]);
        assert_eq!(
            capture(&plan, &json_lines(&changed), 1, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("build_feature_missing")
        );
        let mut host_only = valid.clone();
        assert_eq!(host_only[0]["features"], json!(["test-harness-override"]));
        host_only.remove(0);
        host_only[0]["features"] = json!(["test-harness-override"]);
        assert_eq!(
            capture(&plan, &json_lines(&host_only), 1, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("build_feature_missing")
        );
        let mut unsafe_host = valid;
        assert_eq!(unsafe_host[1]["features"], json!([]));
        unsafe_host[1]["features"] = json!(["test-harness-override", "insecure-bidders"]);
        assert_eq!(
            capture(&plan, &json_lines(&unsafe_host), 1, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("build_feature_missing")
        );
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn spin_handoff_binds_receipt_identity_and_the_exact_staged_component() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("spin", &supervisor).await;
        let build = artifact(&plan);
        for field in [
            "target",
            "profile",
            "source_sha256",
            "fixture_metadata_sha256",
            "build_features",
            "artifact_sha256",
            "started_ms",
            "artifact",
        ] {
            let mut changed = serde_json::to_value(&build).unwrap();
            changed[field] = match field {
                "build_features" => json!(["spin"]),
                "started_ms" => json!(0_u64),
                "artifact_sha256" | "source_sha256" | "fixture_metadata_sha256" => {
                    json!("b".repeat(64))
                }
                "artifact" => {
                    json!("/repository/target/wasm32-wasip2/release/auctioneer_adapter_spin.wasm")
                }
                _ => json!("wrong"),
            };
            let bad: BuildReceipt = serde_json::from_value(changed).unwrap();
            assert_eq!(
                spin(&plan, &bad, &supervisor).await.unwrap_err(),
                HarnessError::new(if field == "artifact_sha256" {
                    "artifact_digest"
                } else {
                    "artifact_identity"
                })
            );
        }
        let input = plan.workspace.join("spin-input.json");
        io::write_json(
            &input,
            &json!({"preparation":plan,"build":build}),
            RECEIPT_CAP,
        )
        .unwrap();
        let result = stage_spin(&input, &supervisor).await.unwrap();
        let manifest_path = Path::new(result["manifest"].as_str().unwrap());
        let manifest = preparation::parse_toml(&fs::read(manifest_path).unwrap()).unwrap();
        let component = &manifest["component"]["auctioneer-adapter-spin"];
        assert_eq!(
            component["source"].as_str(),
            Some("./auctioneer_adapter_spin.wasm")
        );
        assert!(component.get("build").is_none());
        let staged = manifest_path
            .parent()
            .unwrap()
            .join(component["source"].as_str().unwrap());
        assert_eq!(
            io::file_digest(&staged, FILE_CAP).unwrap(),
            build.artifact_sha256
        );
        preparation::verify_production(&plan).unwrap();
        supervisor.cleanup().await.unwrap();
    }

    pub async fn release(
        supervisor: &process::Supervisor,
    ) -> (
        tempfile::TempDir,
        tempfile::TempDir,
        tempfile::TempDir,
        Preparation,
        BuildReceipt,
        ReleaseMetadata,
        ReleaseAttestation,
    ) {
        let (source, work, plan) = preparation::tests::prepared("fastly", supervisor).await;
        let build = artifact(&plan);
        let bundle = tempfile::tempdir().unwrap();
        let package = tempfile::tempdir().unwrap();
        fs::create_dir_all(package.path().join("bin")).unwrap();
        fs::copy(&build.artifact, package.path().join("bin/main.wasm")).unwrap();
        let adapter_bytes = fs::read(
            plan.repo_root
                .join("crates/auctioneer-adapter-fastly/fastly.toml"),
        )
        .unwrap();
        fs::write(package.path().join("fastly.toml"), &adapter_bytes).unwrap();
        let archive = bundle.path().join("package.tar.gz");
        let mut tar_spec = process::ProcessSpec::new("/usr/bin/tar");
        tar_spec.args = vec![
            "-czf".into(),
            archive.as_os_str().to_owned(),
            "-C".into(),
            package.path().as_os_str().to_owned(),
            "bin/main.wasm".into(),
            "fastly.toml".into(),
        ];
        tar_spec.env = preparation::tool_environment();
        tar_spec.env.insert("COPYFILE_DISABLE".into(), "1".into());
        supervisor.run(tar_spec).await.unwrap();
        fs::write(
            bundle.path().join("auctioneer-cli"),
            b"synthetic offline CLI member",
        )
        .unwrap();
        fs::write(bundle.path().join("fastly.toml"), &adapter_bytes).unwrap();
        let mut application =
            preparation::parse_toml(&fs::read(plan.repo_root.join("edgezero.toml")).unwrap())
                .unwrap();
        application["adapters"]["fastly"]["adapter"]["manifest"] =
            toml::Value::String("fastly.toml".to_owned());
        fs::write(
            bundle.path().join("edgezero.toml"),
            preparation::encode_toml(&application).unwrap(),
        )
        .unwrap();
        let member = |path: &str| ReleaseMember {
            path: path.to_owned(),
            sha256: io::file_digest(&bundle.path().join(path), FILE_CAP).unwrap(),
        };
        let metadata = ReleaseMetadata {
            format: 1,
            lifecycle_protocol: 1,
            source_revision: plan.auctioneer_commit.clone(),
            adapter: "fastly".to_owned(),
            app_cli: member("auctioneer-cli"),
            package: member("package.tar.gz"),
            manifests: ReleaseManifests {
                edgezero: member("edgezero.toml"),
                adapter: member("fastly.toml"),
            },
        };
        fs::write(
            bundle.path().join("release.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        let attestation = ReleaseAttestation {
            source_sha256: plan.source_sha256.clone(),
            artifact_sha256: build.artifact_sha256.clone(),
            build_features: build.build_features.clone(),
            package_sha256: metadata.package.sha256.clone(),
            app_cli_sha256: metadata.app_cli.sha256.clone(),
            release_sha256: io::file_digest(&bundle.path().join("release.json"), FILE_CAP).unwrap(),
        };
        (source, work, bundle, plan, build, metadata, attestation)
    }

    #[tokio::test]
    async fn complete_fastly_bundle_handoff_requires_every_member_digest_identity_and_exact_set() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, bundle, plan, build, metadata, attestation) =
            release(&supervisor).await;
        let mut checked = 0_usize;
        for member in [
            "release.json",
            "auctioneer-cli",
            "package.tar.gz",
            "edgezero.toml",
            "fastly.toml",
        ] {
            let file = bundle.path().join(member);
            let bytes = fs::read(&file).unwrap();
            fs::remove_file(&file).unwrap();
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &attestation, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_invalid")
            );
            fs::write(&file, b"changed").unwrap();
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &attestation, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_invalid")
            );
            fs::write(&file, bytes).unwrap();
            checked = checked.checked_add(2).unwrap();
        }
        for field in [
            "source_sha256",
            "artifact_sha256",
            "package_sha256",
            "app_cli_sha256",
            "release_sha256",
            "build_features",
        ] {
            let mut changed = serde_json::to_value(&attestation).unwrap();
            changed[field] = if field == "build_features" {
                json!(["fastly"])
            } else {
                json!("b".repeat(64))
            };
            let bad = serde_json::from_value(changed).unwrap();
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &bad, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_identity")
            );
            checked = checked.checked_add(1).unwrap();
        }
        fs::write(bundle.path().join("extra"), b"extra").unwrap();
        assert_eq!(
            fastly(&plan, &build, bundle.path(), &attestation, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("release_invalid")
        );
        fs::remove_file(bundle.path().join("extra")).unwrap();
        let input = plan.workspace.join("fastly-input.json");
        io::write_json(&input,&json!({"preparation":plan,"build":build,"bundle_root":bundle.path(),"attestation":attestation}),RECEIPT_CAP).unwrap();
        let result = stage_fastly(&input, &supervisor).await.unwrap();
        assert_eq!(result["sdk_verification"], "required_at_deploy");
        assert_eq!(result["deploy_args"][2], "fastly");
        assert_eq!(result["deploy_args"][3], "--application-release");
        assert_eq!(result["deploy_args"][5], "--staging");
        let staged_root = Path::new(result["root"].as_str().unwrap());
        let (staged, _) = verify_bundle(staged_root, &plan.auctioneer_commit).unwrap();
        assert_eq!(
            serde_json::to_value(staged).unwrap(),
            serde_json::to_value(metadata).unwrap()
        );
        assert_eq!(checked, 16);
        supervisor.cleanup().await.unwrap();
    }

    fn fastly_package_fixture(
        members: &[(&str, EntryType, &[u8])],
    ) -> (tempfile::TempDir, PathBuf) {
        use flate2::{Compression, read::GzDecoder, write::GzEncoder};
        use std::io::Read as _;

        let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
        for (name, kind, bytes) in members {
            let mut header = tar::Header::new_ustar();
            header.set_entry_type(*kind);
            header.set_size(u64::try_from(bytes.len()).unwrap());
            header.set_mode(0o600);
            header.set_cksum();
            archive.append_data(&mut header, name, *bytes).unwrap();
        }
        let bytes = archive.into_inner().unwrap().finish().unwrap();
        let mut observed = tar::Archive::new(GzDecoder::new(bytes.as_slice()));
        let mut entries = observed.entries().unwrap();
        for (name, kind, expected) in members {
            let mut entry = entries.next().unwrap().unwrap();
            assert_eq!(entry.header().path_bytes().as_ref(), name.as_bytes());
            assert_eq!(entry.header().entry_type(), *kind);
            let mut body = Vec::new();
            entry.read_to_end(&mut body).unwrap();
            assert_eq!(body, *expected);
        }
        assert!(entries.next().is_none());
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("package.tar.gz");
        fs::write(&path, bytes).unwrap();
        assert!(path.is_file());
        (directory, path)
    }

    async fn valid_fastly_package_directories(directories: [&str; 2]) {
        let supervisor = process::Supervisor::new();
        let (_directory, path) = fastly_package_fixture(&[
            (directories[0], EntryType::Directory, b""),
            (directories[1], EntryType::Directory, b""),
            (
                "fictional-fastly/bin/main.wasm",
                EntryType::Regular,
                b"\0asm\x01\0\0\0",
            ),
            (
                "fictional-fastly/fastly.toml",
                EntryType::Regular,
                b"name = 'fictional-fastly'\n",
            ),
        ]);
        let receipt = verify_package(
            &supervisor,
            &path,
            "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
            "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef",
        )
        .await
        .unwrap();
        assert_eq!(receipt.artifact_member, "fictional-fastly/bin/main.wasm");
        assert_eq!(receipt.manifest_member, "fictional-fastly/fastly.toml");
        assert_eq!(
            receipt.artifact_sha256,
            "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476"
        );
        assert_eq!(
            receipt.manifest_sha256,
            "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef"
        );
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn fastly_package_accepts_bare_directory_headers() {
        valid_fastly_package_directories(["fictional-fastly", "fictional-fastly/bin"]).await;
    }

    #[tokio::test]
    async fn fastly_package_accepts_slash_suffixed_directory_headers() {
        valid_fastly_package_directories(["fictional-fastly/", "fictional-fastly/bin/"]).await;
    }

    #[tokio::test]
    async fn fastly_package_refuses_selected_directories_with_regular_subtrees() {
        let supervisor = process::Supervisor::new();
        for (selected, child, body, regular, regular_body) in [
            (
                "fictional-fastly/bin/main.wasm",
                "fictional-fastly/bin/main.wasm/payload",
                b"\0asm\x01\0\0\0".as_slice(),
                "fictional-fastly/fastly.toml",
                b"name = 'fictional-fastly'\n".as_slice(),
            ),
            (
                "fictional-fastly/fastly.toml",
                "fictional-fastly/fastly.toml/payload",
                b"name = 'fictional-fastly'\n".as_slice(),
                "fictional-fastly/bin/main.wasm",
                b"\0asm\x01\0\0\0".as_slice(),
            ),
        ] {
            let (_directory, path) = fastly_package_fixture(&[
                (selected, EntryType::Directory, b""),
                (child, EntryType::Regular, body),
                (regular, EntryType::Regular, regular_body),
            ]);
            assert_eq!(
                verify_package(
                    &supervisor,
                    &path,
                    "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
                    "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef",
                )
                .await
                .unwrap_err(),
                HarnessError::new("release_invalid")
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[test]
    fn fastly_package_listing_refuses_descendants_of_selected_regular_members() {
        for selected in [
            "fictional-fastly/bin/main.wasm",
            "fictional-fastly/fastly.toml",
        ] {
            for suffix in [".backup", "-extra"] {
                let names = vec![
                    "fictional-fastly/bin/main.wasm".to_owned(),
                    "fictional-fastly/fastly.toml".to_owned(),
                    format!("{selected}{suffix}"),
                ];
                let (parsed, artifact, manifest) =
                    package_members(names.join("\n").as_bytes()).unwrap();
                assert_eq!(parsed, names);
                assert_eq!(
                    package_entry_types(
                        b"- artifact\n- manifest\n- sibling\n",
                        &parsed,
                        &artifact,
                        &manifest,
                    ),
                    Ok(()),
                    "{selected}{suffix}"
                );
            }
            for (suffix, verbose) in [
                ("payload", b"- artifact\n- manifest\n- child\n".as_slice()),
                ("payload", b"- artifact\n- manifest\nd child\n".as_slice()),
                ("payload/", b"- artifact\n- manifest\nd child\n".as_slice()),
            ] {
                let names = vec![
                    "fictional-fastly/bin/main.wasm".to_owned(),
                    "fictional-fastly/fastly.toml".to_owned(),
                    format!("{selected}/{suffix}"),
                ];
                let listing = names.join("\n");
                let (parsed, artifact, manifest) = package_members(listing.as_bytes()).unwrap();
                assert_eq!(parsed, names);
                assert_eq!(
                    package_entry_types(verbose, &parsed, &artifact, &manifest),
                    Err(HarnessError::new("release_invalid")),
                    "{selected}/{suffix}"
                );
            }
        }
    }

    #[tokio::test]
    async fn fastly_package_refuses_directory_descendants_with_intact_payload_digests() {
        let supervisor = process::Supervisor::new();
        for selected in [
            "fictional-fastly/bin/main.wasm",
            "fictional-fastly/fastly.toml",
        ] {
            for suffix in ["payload", "payload/"] {
                let child = format!("{selected}/{suffix}");
                let (_directory, path) = fastly_package_fixture(&[
                    (
                        "fictional-fastly/bin/main.wasm",
                        EntryType::Regular,
                        b"\0asm\x01\0\0\0",
                    ),
                    (
                        "fictional-fastly/fastly.toml",
                        EntryType::Regular,
                        b"name = 'fictional-fastly'\n",
                    ),
                    (&child, EntryType::Directory, b""),
                ]);
                assert_eq!(
                    verify_package(
                        &supervisor,
                        &path,
                        "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
                        "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef",
                    )
                    .await
                    .unwrap_err(),
                    HarnessError::new("release_invalid"),
                    "{selected}/{suffix}"
                );
            }
        }
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn fastly_package_refuses_split_regular_payloads_with_matching_combined_digests() {
        let supervisor = process::Supervisor::new();
        for (selected, first, second, regular, regular_body, expected) in [
            (
                "fictional-fastly/bin/main.wasm",
                b"\0asm".as_slice(),
                b"\x01\0\0\0".as_slice(),
                "fictional-fastly/fastly.toml",
                b"name = 'fictional-fastly'\n".as_slice(),
                "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
            ),
            (
                "fictional-fastly/fastly.toml",
                b"name = '".as_slice(),
                b"fictional-fastly'\n".as_slice(),
                "fictional-fastly/bin/main.wasm",
                b"\0asm\x01\0\0\0".as_slice(),
                "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef",
            ),
        ] {
            let child = format!("{selected}/payload");
            let (_directory, path) = fastly_package_fixture(&[
                (selected, EntryType::Regular, first),
                (&child, EntryType::Regular, second),
                (regular, EntryType::Regular, regular_body),
            ]);
            assert_ne!(io::sha256(first), expected);
            assert_eq!(io::sha256(&[first, second].concat()), expected);
            assert_eq!(
                verify_package(
                    &supervisor,
                    &path,
                    "93a44bbb96c751218e4c00d479e4c14358122a389acca16205b1e4d0dc5f9476",
                    "df725bf31dc304c1b9112a0a0e35f26eee26abaabda49bffe155433aa7c4b7ef",
                )
                .await
                .unwrap_err(),
                HarnessError::new("release_invalid"),
                "{selected}"
            );
        }
        supervisor.cleanup().await.unwrap();
    }

    #[test]
    fn fastly_package_listing_types_bind_count_suffixes_and_selected_regular_members() {
        let names = vec![
            "fictional-fastly".to_owned(),
            "fictional-fastly/bin/main.wasm".to_owned(),
            "fictional-fastly/fastly.toml".to_owned(),
        ];
        let check = |bytes: &[u8], entries: &[String]| {
            package_entry_types(
                bytes,
                entries,
                "fictional-fastly/bin/main.wasm",
                "fictional-fastly/fastly.toml",
            )
        };
        let mut checked = 0_u32;
        for valid in [
            b"d parent\n- artifact\n- manifest\n".as_slice(),
            b"- additional-regular\n- artifact\n- manifest\n".as_slice(),
        ] {
            assert_eq!(check(valid, &names), Ok(()));
            checked = checked.checked_add(1).unwrap();
        }
        let slash_names = vec![
            "fictional-fastly/".to_owned(),
            "fictional-fastly/bin/main.wasm".to_owned(),
            "fictional-fastly/fastly.toml".to_owned(),
        ];
        assert_eq!(
            check(b"d parent\n- artifact\n- manifest\n", &slash_names),
            Ok(())
        );
        checked = checked.checked_add(1).unwrap();
        assert_eq!(check(b"", &[]), Err(HarnessError::new("release_invalid")));
        checked = checked.checked_add(1).unwrap();
        for invalid in [
            b"".as_slice(),
            b"d parent\n- artifact\n".as_slice(),
            b"d parent\n- artifact\n- manifest\n- extra\n".as_slice(),
            b"\n- artifact\n- manifest\n".as_slice(),
            b"d parent\nd artifact\n- manifest\n".as_slice(),
            b"d parent\n- artifact\nd manifest\n".as_slice(),
            b"\xff\n- artifact\n- manifest\n".as_slice(),
        ] {
            assert_eq!(
                check(invalid, &names),
                Err(HarnessError::new("release_invalid"))
            );
            checked = checked.checked_add(1).unwrap();
        }
        assert_eq!(
            check(b"- parent\n- artifact\n- manifest\n", &slash_names),
            Err(HarnessError::new("release_invalid"))
        );
        checked = checked.checked_add(1).unwrap();
        for unsafe_type in [b'l', b'h', b'c', b'b', b'p', b's', b'?', 0] {
            for slot in 0..3 {
                let mut lines = *b"d--";
                lines[slot] = unsafe_type;
                let bytes = [lines[0], b'\n', lines[1], b'\n', lines[2], b'\n'];
                assert_eq!(
                    check(&bytes, &names),
                    Err(HarnessError::new("release_invalid"))
                );
                checked = checked.checked_add(1).unwrap();
            }
        }
        assert_eq!(checked, 36);
    }

    #[test]
    fn package_member_names_reject_traversal_duplicates_and_ambiguous_components() {
        let (_, artifact_member, manifest_member) =
            package_members(b"bin/main.wasm\nfastly.toml\n").unwrap();
        assert_eq!(artifact_member, "bin/main.wasm");
        assert_eq!(manifest_member, "fastly.toml");
        for names in [
            "../bin/main.wasm\nfastly.toml\n",
            "/bin/main.wasm\nfastly.toml\n",
            "bin/main.wasm\nfastly.toml\nfastly.toml\n",
            "bin/main.wasm\na/bin/main.wasm\nfastly.toml\n",
            "bin/main.wasm\nfastly.toml\na/fastly.toml\n",
            "bin/main.wasm\n",
        ] {
            assert_eq!(
                package_members(names.as_bytes()).unwrap_err(),
                HarnessError::new("release_invalid")
            );
        }
    }

    #[tokio::test]
    async fn release_metadata_and_member_type_changes_cannot_be_reauthorized_by_rehashing() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, bundle, plan, build, metadata, attestation) =
            release(&supervisor).await;
        for (field, value) in [
            ("adapter", json!("spin")),
            ("format", json!(2_u8)),
            ("lifecycle_protocol", json!(2_u8)),
            ("source_revision", json!("b".repeat(40))),
        ] {
            let mut edited = serde_json::to_value(&metadata).unwrap();
            edited[field] = value;
            let bytes = serde_json::to_vec(&edited).unwrap();
            fs::write(bundle.path().join("release.json"), &bytes).unwrap();
            let resigned = ReleaseAttestation {
                release_sha256: io::sha256(&bytes),
                ..attestation.clone()
            };
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &resigned, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_invalid")
            );
        }
        fs::write(
            bundle.path().join("release.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        #[cfg(unix)]
        let links_removed = {
            use std::os::unix::fs::symlink;
            let path = bundle.path().join("auctioneer-cli");
            let outside = tempfile::NamedTempFile::new().unwrap();
            fs::write(outside.path(), fs::read(&path).unwrap()).unwrap();
            fs::remove_file(&path).unwrap();
            symlink(outside.path(), &path).unwrap();
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &attestation, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_invalid")
            );
            fs::remove_file(&path).unwrap();
            fs::hard_link(outside.path(), &path).unwrap();
            assert_eq!(
                fastly(&plan, &build, bundle.path(), &attestation, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("release_invalid")
            );
            fs::remove_file(&path).unwrap();
            !path.exists()
        };
        #[cfg(unix)]
        assert!(links_removed);
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn capture_and_component_handoff_reject_modified_added_deleted_and_untracked_build_inputs()
     {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) =
            preparation::tests::prepared_with_source("spin", &supervisor, |root| {
                fs::write(
                    root.join("crates/auctioneer-core/src/local_untracked.rs"),
                    b"A",
                )
                .unwrap();
            })
            .await;
        let mut checked = 0_usize;
        for boundary in ["capture", "handoff"] {
            for mutation in ["modify", "add", "delete", "untracked_modify"] {
                assert!(
                    preparation::git(
                        &supervisor,
                        &plan.repo_root,
                        &[
                            "ls-files",
                            "--",
                            "crates/auctioneer-core/src/local_untracked.rs"
                        ],
                        INPUT_CAP,
                    )
                    .await
                    .unwrap()
                    .is_empty()
                );
                let build = artifact(&plan);
                let file = plan.repo_root.join(if mutation == "untracked_modify" {
                    "crates/auctioneer-core/src/local_untracked.rs"
                } else if mutation == "add" {
                    "crates/auctioneer-core/src/new_source.rs"
                } else {
                    "crates/auctioneer-core/src/lib.rs"
                });
                let original = if mutation == "add" {
                    assert!(!file.try_exists().unwrap());
                    None
                } else {
                    Some(fs::read(&file).unwrap())
                };
                if mutation == "delete" {
                    fs::remove_file(&file).unwrap();
                } else {
                    fs::write(&file, b"changed").unwrap();
                }
                let result = if boundary == "capture" {
                    capture(
                        &plan,
                        &json_lines(&messages(&plan, &build.artifact)),
                        1,
                        &supervisor,
                    )
                    .await
                    .map(|_receipt| ())
                } else {
                    spin(&plan, &build, &supervisor).await.map(|_receipt| ())
                };
                assert_eq!(
                    result.unwrap_err(),
                    HarnessError::new("source_changed"),
                    "{boundary}:{mutation}"
                );
                if let Some(bytes) = original {
                    fs::write(file, bytes).unwrap();
                } else {
                    fs::remove_file(file).unwrap();
                }
                preparation::verify_frozen_inputs(&plan, &supervisor)
                    .await
                    .unwrap();
                checked = checked.checked_add(1).unwrap();
            }
        }
        assert_eq!(checked, 8);
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn capture_and_component_handoff_reject_each_isolated_metadata_member_change() {
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("spin", &supervisor).await;
        let mut checked = 0_usize;
        for boundary in ["capture", "handoff"] {
            for mutation in ["modify", "add", "delete"] {
                let build = artifact(&plan);
                let file = if mutation == "add" {
                    plan.bidders_dir.join("extra.toml")
                } else {
                    fs::read_dir(&plan.bidders_dir)
                        .unwrap()
                        .map(|entry| entry.unwrap().path().join("bidder.toml"))
                        .filter(|path| path.is_file())
                        .min()
                        .unwrap()
                };
                let original = if mutation == "add" {
                    assert!(!file.try_exists().unwrap());
                    None
                } else {
                    Some(fs::read(&file).unwrap())
                };
                if mutation == "delete" {
                    fs::remove_file(&file).unwrap();
                } else {
                    fs::write(&file, b"changed").unwrap();
                }
                let result = if boundary == "capture" {
                    capture(
                        &plan,
                        &json_lines(&messages(&plan, &build.artifact)),
                        1,
                        &supervisor,
                    )
                    .await
                    .map(|_receipt| ())
                } else {
                    spin(&plan, &build, &supervisor).await.map(|_receipt| ())
                };
                assert_eq!(
                    result.unwrap_err(),
                    HarnessError::new("fixture_changed"),
                    "{boundary}:{mutation}"
                );
                if let Some(bytes) = original {
                    fs::write(file, bytes).unwrap();
                } else {
                    fs::remove_file(file).unwrap();
                }
                preparation::verify_frozen_inputs(&plan, &supervisor)
                    .await
                    .unwrap();
                checked = checked.checked_add(1).unwrap();
            }
        }
        assert_eq!(checked, 6);
        supervisor.cleanup().await.unwrap();
    }

    #[tokio::test]
    async fn component_identity_refuses_missing_stale_linked_and_rehashed_non_wasm_files() {
        use std::fs::{File, FileTimes};
        let supervisor = process::Supervisor::new();
        let (_source, _work, plan) = preparation::tests::prepared("spin", &supervisor).await;
        let build = artifact(&plan);
        fs::remove_file(&build.artifact).unwrap();
        assert_eq!(
            verify_artifact(&plan, &build, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("artifact_missing")
        );
        fs::write(&build.artifact, b"\0asm\x01\0\0\0").unwrap();
        File::options()
            .write(true)
            .open(&build.artifact)
            .unwrap()
            .set_times(FileTimes::new().set_modified(UNIX_EPOCH))
            .unwrap();
        assert_eq!(
            verify_artifact(&plan, &build, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("artifact_stale")
        );
        File::options()
            .write(true)
            .open(&build.artifact)
            .unwrap()
            .set_times(FileTimes::new().set_modified(SystemTime::now()))
            .unwrap();
        verify_artifact(&plan, &build, &supervisor).await.unwrap();
        fs::write(&build.artifact, b"NOT_WASM").unwrap();
        assert_eq!(
            verify_artifact(&plan, &build, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("artifact_digest")
        );
        let rehashed = BuildReceipt {
            artifact_sha256: io::sha256(b"NOT_WASM"),
            ..build.clone()
        };
        assert_eq!(
            verify_artifact(&plan, &rehashed, &supervisor)
                .await
                .unwrap_err(),
            HarnessError::new("artifact_identity")
        );
        #[cfg(unix)]
        let removed_links = {
            use std::os::unix::fs::symlink;
            let outside = tempfile::NamedTempFile::new().unwrap();
            fs::write(outside.path(), b"\0asm\x01\0\0\0").unwrap();
            fs::remove_file(&build.artifact).unwrap();
            symlink(outside.path(), &build.artifact).unwrap();
            assert_eq!(
                verify_artifact(&plan, &build, &supervisor)
                    .await
                    .unwrap_err(),
                HarnessError::new("artifact_identity")
            );
            fs::remove_file(&build.artifact).unwrap();
            fs::hard_link(outside.path(), &build.artifact).unwrap();
            let hard_link_error = verify_artifact(&plan, &build, &supervisor)
                .await
                .unwrap_err();
            fs::remove_file(&build.artifact).unwrap();
            (hard_link_error, !build.artifact.exists())
        };
        #[cfg(unix)]
        assert_eq!(
            removed_links,
            (HarnessError::new("artifact_identity"), true)
        );
        supervisor.cleanup().await.unwrap();
    }
}
