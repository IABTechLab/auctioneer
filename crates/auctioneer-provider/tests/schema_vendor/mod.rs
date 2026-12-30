//! Checks the approved crates.io payload from revision
//! 24280ebc025661f9743d969c7ea51122e21f205a, with exact patched and added files.

use flate2::read::GzDecoder;
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::str::from_utf8;

const ARCHIVE_PATH: &str = "vendor/jsonschema-macros-core-0.62.0.crate";
const VENDOR_PATH: &str = "vendor/jsonschema-macros-core";
const ARCHIVE_PREFIX: &str = "jsonschema-macros-core-0.62.0/";
const ARCHIVE_SHA256: &str = "e869997df6b45ae196cfa9261861bd21f0b6cc786fc12e8e041e2f0ccf8690f7";
const ACTIVE_PATCHES: [(&str, &str); 3] = [
    (
        "jsonschema-macros-core-0.62.0-type-check.patch",
        "66ff2840a027d5a1b311ff68b66eeb0fd7a9220febb0e58a62109b54257632c5",
    ),
    (
        "jsonschema-macros-core-0.62.0-regex-initialization.patch",
        "781eed59d8ccabdbd0f848ba34f3a434899cc0508080927294878cae056cd4d6",
    ),
    (
        "jsonschema-macros-core-0.62.0-explicit-cache-all-modes.patch",
        "3a2176665de3cb2a51d4992e71de5b3181c819586e17cc7de637647737589992",
    ),
];
const PATCHED_FILES: [(&str, &str); 9] = [
    (
        "Cargo.toml",
        "b95d78397024df0569741bacddd1b27eb6a16de81b228210468257edabb6ed2c",
    ),
    (
        "Cargo.toml.orig",
        "7d596c12ce99bd3b1c2dca6136cf5f99b71b06452d2e5681f27dfcb992f84f1a",
    ),
    (
        "src/lib.rs",
        "138d5613fe6407d0bdc21311e9599b5db77c3b17c9a4b7360e639f73822b8019",
    ),
    (
        "src/context.rs",
        "947da2a39ba2715d6965d8a37286112357e9befd8143e501f058892d22880ba4",
    ),
    (
        "src/codegen.rs",
        "4c19c325c81fd685439de5ffbf77b6c4a712800af5d25f9de5552500cdeb1b8b",
    ),
    (
        "src/codegen/object_schema.rs",
        "e4effb81dba65a019282d7089a38d3911e41bfc93df4dc0fdae701108bbe6112",
    ),
    (
        "src/codegen/emit_root.rs",
        "eb480a90d12ad44be2d4292d9ac486c7d0967c3722fe089782d5368a8ab4b40c",
    ),
    (
        "src/codegen/regex.rs",
        "beb663ab6e5b8e3390c4a5291ceba7ad0da2787edf89903fdab2af476c3bef72",
    ),
    (
        "src/tests.rs",
        "705c6a38142b1b33a74c2dbcf9adfebac5fb87ebdec02155fc6db6a44bbfd29e",
    ),
];
const ADDED_FILES: [(&str, &str); 1] = [(
    "src/codegen/explicit_cache.rs",
    "94a7e12e0b83fe783070f71f1b01b43dd679a84718eb3052163740501358bc47",
)];
const LICENSE_SHA256: &str = "117829c3ca21efb132d81a44b55363d395ab8eea18526873bc828da4c0e5f038";
const MAX_BYTES: u64 = 4 * 1024 * 1024;
const MAX_MEMBER_BYTES: u64 = 512 * 1024;
const MAX_MEMBERS: usize = 512;

/// Identity of the verified compiler archive, active patches and extracted tree.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VerifiedSource {
    canonical_root: PathBuf,
    archive_sha256: String,
    patches: BTreeMap<String, String>,
}

impl VerifiedSource {
    /// Canonical root of the verified extracted compiler tree.
    pub fn canonical_root(&self) -> &Path {
        &self.canonical_root
    }

    pub fn archive_sha256(&self) -> &str {
        &self.archive_sha256
    }

    pub fn patches(&self) -> &BTreeMap<String, String> {
        &self.patches
    }
}

fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn directory(path: &Path) -> Result<(), String> {
    if !fs::symlink_metadata(path)
        .map_err(|error| format!("{}: {error}", path.display()))?
        .is_dir()
    {
        return Err(format!("not a directory: {}", path.display()));
    }
    Ok(())
}

fn read_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("not a regular file: {}", path.display()));
    }
    if metadata.len() > limit {
        return Err(format!("file size limit: {}", path.display()));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit).read_to_end(&mut bytes))
        .map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(bytes)
}

fn published_files(raw: &[u8]) -> Result<BTreeMap<PathBuf, Vec<u8>>, String> {
    let mut decoded = GzDecoder::new(raw).take(MAX_BYTES);
    let mut bytes = Vec::new();
    decoded
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if decoded.limit() == 0 {
        return Err("expanded archive size limit".into());
    }
    let mut archive = tar::Archive::new(bytes.as_slice());
    let mut files = BTreeMap::new();
    for (index, entry_result) in archive
        .entries()
        .map_err(|error| error.to_string())?
        .enumerate()
    {
        if index >= MAX_MEMBERS {
            return Err("archive member limit".into());
        }
        let mut entry = entry_result.map_err(|error| error.to_string())?;
        if !entry.header().entry_type().is_file() || entry.size() > MAX_MEMBER_BYTES {
            return Err("nonregular or oversized archive member".into());
        }
        let encoded_path = entry.path_bytes();
        let name = from_utf8(&encoded_path).map_err(|error| error.to_string())?;
        let relative = name
            .strip_prefix(ARCHIVE_PREFIX)
            .ok_or("archive path escape")?;
        if relative
            .split('/')
            .any(|part| matches!(part, "" | "." | "..") || part.contains(['\\', ':']))
        {
            return Err("archive path escape".into());
        }
        let path = PathBuf::from(relative);
        let mut content = Vec::new();
        entry
            .read_to_end(&mut content)
            .map_err(|error| error.to_string())?;
        if files.insert(path, content).is_some() {
            return Err("duplicate archive member".into());
        }
    }
    if files.len() != 298 {
        return Err("expected 298 published files".into());
    }
    Ok(files)
}

fn verified_patches(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let patch_root = root.join("vendor/patches");
    directory(&patch_root)?;
    let mut patches = BTreeMap::new();
    for (name, expected_sha256) in ACTIVE_PATCHES {
        let actual_sha256 = sha256(&read_file(&patch_root.join(name), MAX_MEMBER_BYTES)?);
        if actual_sha256 != expected_sha256 {
            return Err(format!(
                "compiler patch SHA-256 differs from approved patch: {name}"
            ));
        }
        patches.insert(name.to_owned(), actual_sha256);
    }
    Ok(patches)
}

pub fn verify(root: &Path) -> Result<VerifiedSource, String> {
    let canonical_root = root.canonicalize().map_err(|error| error.to_string())?;
    directory(&canonical_root.join("vendor"))?;
    let raw = read_file(&canonical_root.join(ARCHIVE_PATH), MAX_BYTES)?;
    let archive_sha256 = sha256(&raw);
    if archive_sha256 != ARCHIVE_SHA256 {
        return Err("archive SHA-256 differs from approved crates.io archive".into());
    }
    let patches = verified_patches(&canonical_root)?;
    // Every published member must remain present; only individually pinned bytes may differ.
    let mut expected = published_files(&raw)?;
    let mut added: BTreeMap<_, _> = ADDED_FILES
        .iter()
        .map(|(name, checksum)| (PathBuf::from(*name), *checksum))
        .collect();
    let vendor = canonical_root.join(VENDOR_PATH);
    directory(&vendor)?;
    let mut pending = vec![PathBuf::new()];
    let mut license_seen = false;
    while let Some(parent) = pending.pop() {
        for entry_result in fs::read_dir(vendor.join(parent)).map_err(|error| error.to_string())? {
            let entry = entry_result.map_err(|error| error.to_string())?;
            let path = entry.path();
            let relative = path
                .strip_prefix(&vendor)
                .map_err(|error| error.to_string())?;
            let metadata = fs::symlink_metadata(&path).map_err(|error| error.to_string())?;
            if metadata.is_dir()
                && expected
                    .keys()
                    .chain(added.keys())
                    .any(|name| name.starts_with(relative))
            {
                pending.push(relative.to_owned());
                continue;
            }
            if !metadata.is_file() {
                return Err(format!("unexpected vendor entry: {}", relative.display()));
            }
            let original = expected.remove(relative);
            let addition = added.remove(relative);
            if original.is_none() && addition.is_none() && relative != Path::new("LICENSE") {
                return Err(format!("unexpected vendor entry: {}", relative.display()));
            }
            let actual = read_file(&path, MAX_MEMBER_BYTES)?;
            if let Some(expected_sha256) = addition {
                if sha256(&actual) != expected_sha256 {
                    return Err(format!(
                        "added SHA-256 differs from approved addition: {}",
                        relative.display()
                    ));
                }
                continue;
            }
            if let Some((_, expected_sha256)) = PATCHED_FILES
                .iter()
                .find(|(name, _)| relative == Path::new(name))
            {
                if sha256(&actual) != *expected_sha256 {
                    return Err(format!(
                        "patched SHA-256 differs from approved patch: {}",
                        relative.display()
                    ));
                }
                continue;
            }
            if relative == Path::new("LICENSE") {
                if sha256(&actual) != LICENSE_SHA256 {
                    return Err("LICENSE SHA-256 differs from approved license".into());
                }
                license_seen = true;
                continue;
            }
            if original.as_deref() != Some(actual.as_slice()) {
                return Err(format!("vendor bytes differ: {}", relative.display()));
            }
        }
    }
    if !expected.is_empty() {
        return Err("missing vendor files".into());
    }
    if !added.is_empty() {
        return Err(format!(
            "missing added vendor files: {}",
            added
                .keys()
                .map(|name| name.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    if !license_seen {
        return Err("missing LICENSE".into());
    }
    Ok(VerifiedSource {
        canonical_root: vendor.canonicalize().map_err(|error| error.to_string())?,
        archive_sha256,
        patches,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        ADDED_FILES, ARCHIVE_PATH, MAX_MEMBER_BYTES, PATCHED_FILES, VENDOR_PATH, published_files,
        read_file, sha256, verify,
    };
    use std::collections::BTreeMap;
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::path::Path;
    use tempfile::TempDir;

    fn copy_tree(source: &Path, destination: &Path) {
        fs::create_dir_all(destination).unwrap();
        for entry_result in fs::read_dir(source).unwrap() {
            let entry = entry_result.unwrap();
            let target = destination.join(entry.file_name());
            let metadata = fs::symlink_metadata(entry.path()).unwrap();
            if metadata.is_dir() {
                copy_tree(&entry.path(), &target);
            } else {
                assert!(metadata.is_file());
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }

    fn fixture() -> TempDir {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let temporary = tempfile::tempdir().unwrap();
        fs::create_dir_all(temporary.path().join("vendor")).unwrap();
        fs::copy(root.join(ARCHIVE_PATH), temporary.path().join(ARCHIVE_PATH)).unwrap();
        copy_tree(&root.join(VENDOR_PATH), &temporary.path().join(VENDOR_PATH));
        fs::create_dir_all(temporary.path().join("vendor/patches")).unwrap();
        for name in [
            "jsonschema-macros-core-0.62.0-type-check.patch",
            "jsonschema-macros-core-0.62.0-regex-initialization.patch",
            "jsonschema-macros-core-0.62.0-explicit-cache-all-modes.patch",
        ] {
            let relative = Path::new("vendor/patches").join(name);
            let approved = read_file(&root.join(&relative), MAX_MEMBER_BYTES).unwrap();
            fs::write(temporary.path().join(relative), approved).unwrap();
        }
        assert_eq!(
            verify(temporary.path()).unwrap().canonical_root(),
            temporary
                .path()
                .join(VENDOR_PATH)
                .canonicalize()
                .unwrap()
                .as_path()
        );
        temporary
    }

    #[test]
    fn approved_fixture_returns_the_canonical_vendor_path_and_reviewed_identities() {
        let temporary = fixture();
        let source = verify(&temporary.path().join("vendor/..")).unwrap();
        assert_eq!(
            source.canonical_root(),
            temporary
                .path()
                .join(VENDOR_PATH)
                .canonicalize()
                .unwrap()
                .as_path()
        );
        assert_eq!(
            source.archive_sha256(),
            "e869997df6b45ae196cfa9261861bd21f0b6cc786fc12e8e041e2f0ccf8690f7"
        );
        assert_eq!(
            source.patches(),
            &BTreeMap::from([
                (
                    "jsonschema-macros-core-0.62.0-type-check.patch".to_owned(),
                    "66ff2840a027d5a1b311ff68b66eeb0fd7a9220febb0e58a62109b54257632c5".to_owned(),
                ),
                (
                    "jsonschema-macros-core-0.62.0-regex-initialization.patch".to_owned(),
                    "781eed59d8ccabdbd0f848ba34f3a434899cc0508080927294878cae056cd4d6".to_owned(),
                ),
                (
                    "jsonschema-macros-core-0.62.0-explicit-cache-all-modes.patch".to_owned(),
                    "3a2176665de3cb2a51d4992e71de5b3181c819586e17cc7de637647737589992".to_owned(),
                ),
            ])
        );
    }

    #[test]
    fn rejects_wrong_archive_before_using_its_contents() {
        let temporary = fixture();
        fs::write(
            temporary.path().join(ARCHIVE_PATH),
            b"not the approved archive",
        )
        .unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("archive SHA-256")
        );
    }

    #[test]
    fn rejects_edits_to_unpatched_source_lock_and_vcs_provenance() {
        let temporary = fixture();
        for name in [
            "src/codegen/dispatch.rs",
            "Cargo.lock",
            ".cargo_vcs_info.json",
        ] {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let original = fs::read(&path).unwrap();
            let mut changed = original.clone();
            changed.push(b'\n');
            fs::write(&path, changed).unwrap();
            let error = verify(temporary.path()).unwrap_err();
            assert!(error.contains("vendor bytes differ"), "{name}: {error}");
            assert!(error.contains(name), "{error}");
            fs::write(path, original).unwrap();
        }
    }

    #[test]
    fn rejects_reverting_each_approved_patch_to_the_published_source() {
        let temporary = fixture();
        let bytes = fs::read(temporary.path().join(ARCHIVE_PATH)).unwrap();
        let published = published_files(&bytes).unwrap();
        for (name, _) in PATCHED_FILES {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let approved = fs::read(&path).unwrap();
            fs::write(&path, &published[Path::new(name)]).unwrap();
            let result = verify(temporary.path());
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
            let error = result.unwrap_err();
            assert!(error.contains("patched SHA-256"), "{name}: {error}");
            assert!(error.contains(name), "{error}");
        }
    }

    #[test]
    fn rejects_edits_to_each_approved_patch() {
        let temporary = fixture();
        for (name, _) in PATCHED_FILES {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let approved = fs::read(&path).unwrap();
            let mut changed = approved.clone();
            changed.push(b'\n');
            fs::write(&path, changed).unwrap();
            let result = verify(temporary.path());
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
            let error = result.unwrap_err();
            assert!(error.contains("patched SHA-256"), "{name}: {error}");
            assert!(error.contains(name), "{error}");
        }
    }

    #[test]
    fn rejects_edits_to_each_active_compiler_patch_artifact() {
        let temporary = fixture();
        let mut results = Vec::new();
        for entry_result in fs::read_dir(temporary.path().join("vendor/patches")).unwrap() {
            let entry = entry_result.unwrap();
            let path = entry.path();
            let name = entry.file_name().into_string().unwrap();
            let approved = read_file(&path, MAX_MEMBER_BYTES).unwrap();
            let mut changed = approved.clone();
            changed.push(b'\n');
            fs::write(&path, changed).unwrap();
            let result = verify(temporary.path());
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
            results.push((name, result));
        }
        let mut checked = results.iter().map(|row| row.0.as_str()).collect::<Vec<_>>();
        checked.sort_unstable();
        assert_eq!(
            checked,
            [
                "jsonschema-macros-core-0.62.0-explicit-cache-all-modes.patch",
                "jsonschema-macros-core-0.62.0-regex-initialization.patch",
                "jsonschema-macros-core-0.62.0-type-check.patch",
            ]
        );
        for (name, result) in results {
            assert_eq!(
                result,
                Err(format!(
                    "compiler patch SHA-256 differs from approved patch: {name}"
                )),
                "{name}"
            );
        }
    }

    #[test]
    fn patch_and_addition_membership_preserves_all_298_published_files() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let published = published_files(&fs::read(root.join(ARCHIVE_PATH)).unwrap()).unwrap();
        assert_eq!(published.len(), 298);
        for (name, _) in PATCHED_FILES {
            assert!(published.contains_key(Path::new(name)), "{name}");
        }
        for (name, _) in ADDED_FILES {
            assert!(!published.contains_key(Path::new(name)), "{name}");
        }
        assert!(!published.contains_key(Path::new("LICENSE")));
    }

    #[test]
    fn rejects_deleting_each_patched_published_file() {
        let temporary = fixture();
        for (name, _) in PATCHED_FILES {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let approved = fs::read(&path).unwrap();
            fs::remove_file(&path).unwrap();
            let result = verify(temporary.path());
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
            assert!(
                result.unwrap_err().contains("missing vendor files"),
                "{name}"
            );
        }
    }

    #[test]
    fn rejects_changed_deleted_or_renamed_added_files() {
        let temporary = fixture();
        for (name, _) in ADDED_FILES {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let approved = fs::read(&path).unwrap();
            let mut changed = approved.clone();
            changed.push(b'\n');
            fs::write(&path, changed).unwrap();
            let changed_error = verify(temporary.path()).unwrap_err();
            assert!(
                changed_error.contains("added SHA-256"),
                "{name}: {changed_error}"
            );
            assert!(changed_error.contains(name), "{changed_error}");

            fs::remove_file(&path).unwrap();
            let missing_error = verify(temporary.path()).unwrap_err();
            assert!(
                missing_error.contains("missing added vendor files"),
                "{missing_error}"
            );
            assert!(missing_error.contains(name), "{missing_error}");

            let renamed = path.with_extension("renamed");
            fs::write(&renamed, &approved).unwrap();
            assert!(verify(temporary.path()).is_err(), "renamed {name}");
            fs::remove_file(renamed).unwrap();
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
        }
    }

    #[test]
    fn rejects_replacing_added_files_with_directories() {
        let temporary = fixture();
        for (name, _) in ADDED_FILES {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let approved = fs::read(&path).unwrap();
            fs::remove_file(&path).unwrap();
            fs::create_dir_all(&path).unwrap();
            assert!(verify(temporary.path()).is_err(), "{name}");
            fs::remove_dir(&path).unwrap();
            fs::write(&path, approved).unwrap();
            verify(temporary.path()).unwrap();
        }
    }

    #[test]
    fn rejects_reverting_to_the_two_patch_base_even_with_the_added_module_retained() {
        use std::process::{Command, Stdio};
        use std::thread;
        use std::time::{Duration, Instant};

        let temporary = fixture();
        let vendor = temporary.path().join(VENDOR_PATH);
        let additions: Vec<_> = ADDED_FILES
            .iter()
            .map(|(name, _)| (*name, fs::read(vendor.join(name)).unwrap()))
            .collect();
        let patch = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(
                "../../vendor/patches/jsonschema-macros-core-0.62.0-explicit-cache-all-modes.patch",
            )
            .canonicalize()
            .unwrap();
        let mut child = Command::new("git")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .current_dir(&vendor)
            .args(["apply", "--reverse"])
            .arg(patch)
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let started = Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                assert!(
                    status.success(),
                    "third patch must reverse to the two-patch base"
                );
                break;
            }
            if started.elapsed() >= Duration::from_secs(10) {
                let _killed = child.kill();
                let _reaped = child.wait();
                panic!("third-patch reversal exceeded its deadline");
            }
            thread::sleep(Duration::from_millis(10));
        }
        let published =
            published_files(&fs::read(temporary.path().join(ARCHIVE_PATH)).unwrap()).unwrap();
        for (name, original) in published {
            let actual = fs::read(vendor.join(&name)).unwrap();
            match name.to_str().unwrap() {
                "src/codegen/object_schema.rs" => assert_eq!(
                    sha256(&actual),
                    "e4effb81dba65a019282d7089a38d3911e41bfc93df4dc0fdae701108bbe6112"
                ),
                "src/codegen/emit_root.rs" => assert_eq!(
                    sha256(&actual),
                    "eb480a90d12ad44be2d4292d9ac486c7d0967c3722fe089782d5368a8ab4b40c"
                ),
                _ => assert_eq!(actual, original, "{}", name.display()),
            }
        }
        for (name, _) in &additions {
            assert!(!vendor.join(name).exists(), "{name}");
        }
        verify(temporary.path()).unwrap_err();
        // Restoring the added module must not hide reverted original members.
        for (name, bytes) in additions {
            fs::write(vendor.join(name), bytes).unwrap();
        }
        let error = verify(temporary.path()).unwrap_err();
        assert!(error.contains("patched SHA-256"), "{error}");
    }

    #[test]
    fn rejects_missing_published_files() {
        let temporary = fixture();
        fs::remove_file(temporary.path().join(VENDOR_PATH).join("src/lib.rs")).unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("missing vendor files")
        );
    }

    #[test]
    fn rejects_extra_files_and_empty_directories() {
        let temporary = fixture();
        for name in ["unpublished", "src/codegen/explicit_cache_unreviewed.rs"] {
            let extra = temporary.path().join(VENDOR_PATH).join(name);
            fs::write(&extra, b"extra").unwrap();
            assert!(
                verify(temporary.path())
                    .unwrap_err()
                    .contains("unexpected vendor entry")
            );
            fs::remove_file(&extra).unwrap();
            fs::create_dir_all(&extra).unwrap();
            assert!(
                verify(temporary.path())
                    .unwrap_err()
                    .contains("unexpected vendor entry")
            );
            fs::remove_dir(extra).unwrap();
        }
    }

    #[test]
    fn rejects_modified_or_missing_license() {
        let temporary = fixture();
        let license = temporary.path().join(VENDOR_PATH).join("LICENSE");
        fs::write(&license, b"unapproved license").unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("LICENSE SHA-256")
        );
        fs::remove_file(license).unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("missing LICENSE")
        );
    }

    #[test]
    fn rejects_oversized_archive_and_vendor_member() {
        let temporary = fixture();
        let source = temporary.path().join(VENDOR_PATH).join("src/lib.rs");
        fs::File::create(source)
            .unwrap()
            .set_len(512 * 1024 + 1)
            .unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("file size limit")
        );
        fs::File::create(temporary.path().join(ARCHIVE_PATH))
            .unwrap()
            .set_len(4 * 1024 * 1024 + 1)
            .unwrap();
        assert!(
            verify(temporary.path())
                .unwrap_err()
                .contains("file size limit")
        );
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_members_directories_archive_and_vendor_roots() {
        for relative in [
            "vendor/jsonschema-macros-core/src/lib.rs",
            "vendor/jsonschema-macros-core/src",
            ARCHIVE_PATH,
            VENDOR_PATH,
            "vendor",
        ] {
            let temporary = fixture();
            let path = temporary.path().join(relative);
            let saved = temporary.path().join("saved");
            fs::rename(&path, &saved).unwrap();
            symlink(saved, path).unwrap();
            assert!(verify(temporary.path()).is_err(), "{relative}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinks_for_every_patched_and_added_file() {
        let temporary = fixture();
        for name in PATCHED_FILES
            .iter()
            .map(|(name, _)| *name)
            .chain(ADDED_FILES.iter().map(|(name, _)| *name))
            .chain(["LICENSE"])
        {
            let path = temporary.path().join(VENDOR_PATH).join(name);
            let saved = temporary.path().join("saved");
            fs::rename(&path, &saved).unwrap();
            symlink(&saved, &path).unwrap();
            assert!(verify(temporary.path()).is_err(), "{name}");
            fs::remove_file(&path).unwrap();
            fs::rename(saved, &path).unwrap();
            verify(temporary.path()).unwrap();
        }
    }
}
