//! Bind Cargo metadata and the current invocation's guest output.
use crate::Result;
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::{fs, io::ErrorKind};

const PACKAGE: &str = "auctioneer-adapter-fastly";
const TARGET: &str = "wasm32-wasip1";

pub(super) struct Selection {
    pub id: String,
    pub manifest: PathBuf,
    pub source: PathBuf,
    pub target_dir: PathBuf,
}

fn field<'a>(value: &'a Value, name: &str) -> &'a Value {
    value.get(name).unwrap_or(&Value::Null)
}

fn path(value: &Value) -> Result<PathBuf> {
    let text = value.as_str().ok_or("expected an absolute Cargo path")?;
    let path = PathBuf::from(text);
    super::install::absolute(&path)?;
    Ok(path)
}

fn canonical_file(value: &Value, expected: &Path) -> Result<PathBuf> {
    let path = path(value)?;
    if path != expected
        || fs::canonicalize(&path).map_err(|_error| "Cargo source identity differs")? != path
        || !path.is_file()
    {
        return Err("Cargo source identity differs");
    }
    Ok(path)
}

// Cargo may report an output directory it has not created yet. Resolve the
// existing prefix, preserving every missing component's original spelling.
fn canonical_output(path: &Path) -> Result<()> {
    let mut ancestor = path;
    loop {
        match fs::symlink_metadata(ancestor) {
            Ok(info) => {
                if !info.is_dir()
                    || ancestor
                        .canonicalize()
                        .map_err(|_error| "invalid Cargo output directory")?
                        != ancestor
                {
                    return Err("Cargo target directory has symlinked ancestors");
                }
                return Ok(());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                ancestor = ancestor.parent().ok_or("invalid Cargo output directory")?;
            }
            Err(_error) => return Err("invalid Cargo output directory"),
        }
    }
}

fn one_named<'a>(rows: &'a Value, message: &'static str) -> Result<&'a Value> {
    let mut selected = rows
        .as_array()
        .ok_or(message)?
        .iter()
        .filter(|row| row.get("name").and_then(Value::as_str) == Some(PACKAGE));
    let row = selected.next().ok_or(message)?;
    if selected.next().is_some() {
        return Err(message);
    }
    Ok(row)
}

pub(super) fn metadata(value: &Value, adapter: &Path, workspace: &Path) -> Result<Selection> {
    if path(field(value, "workspace_root"))? != workspace {
        return Err("Cargo workspace identity differs");
    }
    let package = one_named(
        field(value, "packages"),
        "expected exactly one adapter package",
    )?;
    let manifest = canonical_file(field(package, "manifest_path"), &adapter.join("Cargo.toml"))?;
    let id = field(package, "id")
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or("missing Cargo package identity")?
        .to_owned();
    let target = one_named(
        field(package, "targets"),
        "expected exactly one adapter binary",
    )?;
    if !binary(target) {
        return Err("adapter target is not a binary");
    }
    let source = canonical_file(field(target, "src_path"), &adapter.join("src/main.rs"))?;
    let target_dir = path(field(value, "target_directory"))?;
    canonical_output(&target_dir)?;
    Ok(Selection {
        id,
        manifest,
        source,
        target_dir,
    })
}

fn binary(target: &Value) -> bool {
    let only_bin = |value: &Value| {
        value.as_array().is_some_and(|rows| {
            rows.len() == 1 && rows.first().and_then(Value::as_str) == Some("bin")
        })
    };
    only_bin(field(target, "kind")) && only_bin(field(target, "crate_types"))
}

pub(super) fn select(selection: &Selection, stdout: &[u8], success: bool) -> Result<PathBuf> {
    if !success {
        return Err("Cargo build failed");
    }
    let rows: Vec<Value> = stdout
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.iter().all(u8::is_ascii_whitespace))
        .map(|line| serde_json::from_slice(line).map_err(|_error| "invalid Cargo build messages"))
        .collect::<Result<_>>()?;
    if rows.is_empty() || rows.iter().any(|row| !row.is_object()) {
        return Err("invalid Cargo build messages");
    }
    let mut finished = rows
        .iter()
        .filter(|row| field(row, "reason") == "build-finished");
    let final_row = finished
        .next()
        .ok_or("missing final successful Cargo build record")?;
    if finished.next().is_some()
        || rows.last() != Some(final_row)
        || field(final_row, "success") != true
    {
        return Err("missing final successful Cargo build record");
    }
    let expected = selection
        .target_dir
        .join(TARGET)
        .join("release")
        .join(format!("{PACKAGE}.wasm"));
    let mut candidate = None;
    for row in &rows {
        let target = field(row, "target");
        if field(row, "reason") != "compiler-artifact"
            || field(row, "package_id").as_str() != Some(selection.id.as_str())
            || field(target, "name") != PACKAGE
        {
            continue;
        }
        let profile = field(row, "profile");
        if field(row, "manifest_path").as_str() != selection.manifest.to_str()
            || !binary(target)
            || field(target, "src_path").as_str() != selection.source.to_str()
            || field(profile, "opt_level") != "3"
            || field(profile, "debug_assertions") != false
            || field(profile, "test") != false
            || !field(row, "fresh").is_boolean()
        {
            return Err("Cargo artifact identity or release profile differs");
        }
        let executable = path(field(row, "executable"))?;
        let filenames = field(row, "filenames").as_array();
        if executable != expected
            || !filenames
                .is_some_and(|names| names.len() == 1 && names.first() == row.get("executable"))
        {
            return Err("Cargo artifact is not the selected guest output");
        }
        if candidate.replace(executable).is_some() {
            return Err("expected exactly one current guest binary");
        }
    }
    candidate.ok_or("expected exactly one current guest binary")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        install,
        tests::{Fixture, GUEST, lexical, mutate},
    };
    use serde_json::json;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    use std::slice;

    #[test]
    fn fresh_and_incremental_current_output_honors_target_directory() {
        let f = Fixture::new();
        let selection = metadata(&f.metadata, &f.adapter, &f.root).unwrap();
        assert_eq!(selection.id, "fictional-package-id");
        assert_eq!(selection.manifest, f.adapter.join("Cargo.toml"));
        assert_eq!(selection.source, f.adapter.join("src/main.rs"));
        for fresh in [false, true] {
            let mut artifact = f.artifact.clone();
            artifact["fresh"] = json!(fresh);
            let selected = select(
                &selection,
                &Fixture::messages(&[artifact, f.finished.clone()]),
                true,
            )
            .unwrap();
            assert_eq!(selected, f.source);
            install::copy(&selected, &f.destination).unwrap();
            assert_eq!(fs::read(&f.destination).unwrap(), GUEST);
        }
    }

    #[test]
    fn metadata_identity_properties_refuse_independently() {
        let f = Fixture::new();
        for (pointer, value) in [
            ("/workspace_root", json!(f.root.join("other"))),
            ("/target_directory", json!("../target")),
            ("/packages/0/name", json!("foreign")),
            ("/packages/0/id", json!("")),
            (
                "/packages/0/manifest_path",
                json!(f.root.join("Cargo.toml")),
            ),
            ("/packages/0/targets/0/name", json!("foreign")),
            ("/packages/0/targets/0/kind", json!(["lib"])),
            ("/packages/0/targets/0/crate_types", json!(["cdylib"])),
            (
                "/packages/0/targets/0/src_path",
                json!(f.adapter.join("src/foreign.rs")),
            ),
        ] {
            let mut changed = f.metadata.clone();
            mutate(&mut changed, pointer, value);
            f.unchanged(|| metadata(&changed, &f.adapter, &f.root));
        }
        for pointer in ["/packages", "/packages/0/targets"] {
            let mut changed = f.metadata.clone();
            let rows = changed
                .pointer_mut(pointer)
                .unwrap()
                .as_array_mut()
                .unwrap();
            rows.push(rows[0].clone());
            f.unchanged(|| metadata(&changed, &f.adapter, &f.root));
        }
    }

    #[test]
    fn artifact_identity_properties_refuse_independently() {
        let f = Fixture::new();
        let selection = metadata(&f.metadata, &f.adapter, &f.root).unwrap();
        for (pointer, value) in [
            ("/package_id", json!("foreign")),
            ("/manifest_path", json!(f.root.join("Cargo.toml"))),
            ("/target/name", json!("foreign")),
            ("/target/kind", json!(["lib"])),
            ("/target/crate_types", json!(["cdylib"])),
            ("/target/src_path", json!(f.root.join("other.rs"))),
            ("/profile/opt_level", json!("0")),
            ("/profile/debug_assertions", json!(true)),
            ("/profile/test", json!(true)),
            ("/fresh", json!(null)),
            ("/executable", json!(null)),
            ("/filenames", json!([])),
            (
                "/executable",
                json!(
                    selection
                        .target_dir
                        .join("release/auctioneer-adapter-fastly.wasm")
                ),
            ),
            (
                "/executable",
                json!(
                    f.root
                        .join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm")
                ),
            ),
            (
                "/executable",
                json!(
                    selection
                        .target_dir
                        .join("wasm32-wasip1/debug/auctioneer-adapter-fastly.wasm")
                ),
            ),
            (
                "/executable",
                json!(lexical(
                    f.source.parent().unwrap(),
                    "/../release/auctioneer-adapter-fastly.wasm"
                )),
            ),
        ] {
            let mut changed = f.artifact.clone();
            mutate(&mut changed, pointer, value);
            f.unchanged(|| {
                select(
                    &selection,
                    &Fixture::messages(&[changed, f.finished.clone()]),
                    true,
                )
            });
        }
    }

    #[test]
    fn process_and_final_record_properties_refuse_independently() {
        let f = Fixture::new();
        let selection = metadata(&f.metadata, &f.adapter, &f.root).unwrap();
        f.unchanged(|| {
            select(
                &selection,
                &Fixture::messages(&[f.artifact.clone(), f.finished.clone()]),
                false,
            )
        });
        for rows in [
            vec![f.artifact.clone()],
            vec![
                f.artifact.clone(),
                json!({"reason":"build-finished","success":false}),
            ],
            vec![f.artifact.clone(), f.finished.clone(), f.finished.clone()],
            vec![f.finished.clone(), f.artifact.clone()],
            vec![
                f.artifact.clone(),
                f.finished.clone(),
                json!({"reason":"future-incompat-report"}),
            ],
            vec![f.artifact.clone(), f.artifact.clone(), f.finished.clone()],
            vec![f.finished.clone()],
        ] {
            f.unchanged(|| select(&selection, &Fixture::messages(&rows), true));
        }
        // These raw controls intentionally have invalid JSON syntax.
        for malformed in [b"not JSON".as_slice(), b""] {
            f.unchanged(|| select(&selection, malformed, true));
        }
        for nonobject in [json!([]), json!(null), json!(42_i32)] {
            f.unchanged(|| select(&selection, &serde_json::to_vec(&nonobject).unwrap(), true));
        }
        assert!(f.source.is_file(), "stale conventional output exists");
        f.unchanged(|| {
            select(
                &selection,
                &Fixture::messages(slice::from_ref(&f.finished)),
                true,
            )
        });
    }

    #[cfg(unix)]
    #[test]
    fn metadata_source_manifest_and_target_directory_symlinks_refuse() {
        let f = Fixture::new();
        for path in [
            f.adapter.join("Cargo.toml"),
            f.adapter.join("src/main.rs"),
            f.root.join("configured-output"),
        ] {
            assert!(path.exists(), "before-state metadata input exists");
            let original = path.with_extension("original");
            fs::rename(&path, &original).unwrap();
            symlink(&original, &path).unwrap();
            f.unchanged(|| metadata(&f.metadata, &f.adapter, &f.root));
            fs::remove_file(&path).unwrap();
            fs::rename(original, path).unwrap();
        }
    }
    #[test]
    fn missing_output_directory_is_valid_but_lexical_aliases_refuse() {
        let f = Fixture::new();
        let mut value = f.metadata.clone();
        value["target_directory"] = json!(f.root.join("new-output/nested"));
        let selection = metadata(&value, &f.adapter, &f.root).unwrap();
        assert_eq!(selection.target_dir, f.root.join("new-output/nested"));
        assert!(!selection.target_dir.exists());
        for alias in [
            lexical(&f.root, "//configured-output"),
            lexical(&f.root, "/./configured-output"),
            lexical(&f.root, "/configured-output/"),
            lexical(&f.root, "/configured-output/../configured-output"),
        ] {
            value["target_directory"] = json!(alias);
            f.unchanged(|| metadata(&value, &f.adapter, &f.root));
        }
    }

    #[test]
    fn malformed_metadata_and_artifact_members_refuse_without_panicking() {
        let f = Fixture::new();
        for bad in [json!(null), json!([]), json!(42_i32), json!("fictional")] {
            f.unchanged(|| metadata(&bad, &f.adapter, &f.root));
        }
        let selection = metadata(&f.metadata, &f.adapter, &f.root).unwrap();
        for pointer in ["/target", "/profile", "/filenames"] {
            for bad in [json!(null), json!([]), json!(42_i32), json!("fictional")] {
                let mut row = f.artifact.clone();
                mutate(&mut row, pointer, bad);
                f.unchanged(|| {
                    select(
                        &selection,
                        &Fixture::messages(&[row, f.finished.clone()]),
                        true,
                    )
                });
            }
        }
        for bad in [json!(null), json!("true"), json!(1_i32)] {
            let mut finish = f.finished.clone();
            finish["success"] = bad;
            f.unchanged(|| {
                select(
                    &selection,
                    &Fixture::messages(&[f.artifact.clone(), finish]),
                    true,
                )
            });
        }
    }
}
