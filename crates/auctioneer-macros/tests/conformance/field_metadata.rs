use auctioneer_macros::OpenRtbFieldMetadata;
use auctioneer_openrtb::field_metadata::{FieldMetadata as _, Model, Storage};
use std::collections::BTreeSet;
#[cfg(unix)]
use std::env::temp_dir;
use std::fs::{self, read_dir};
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process;
use std::str;
use trybuild::TestCases;

#[test]
fn separate_declarations_in_one_expansion_remain_distinct() {
    macro_rules! declarations {
        () => {{
            fn first() -> &'static Model {
                #[derive(OpenRtbFieldMetadata)]
                struct Slot {}
                Slot::MODEL.expect("compiled model")
            }
            fn second() -> &'static Model {
                #[derive(OpenRtbFieldMetadata)]
                struct Slot {}
                Slot::MODEL.expect("compiled model")
            }
            (first(), second())
        }};
    }
    let (first, second) = declarations!();
    assert_eq!(
        first.rust_name, second.rust_name,
        "exercise location collision"
    );
    assert!(!first.same_declaration(second));
    assert!(first.same_declaration(first));
}

#[test]
fn owned_projections_and_their_aliases_have_identical_storage() {
    trait Wire {
        type Owned;
    }
    impl Wire for &'static () {
        type Owned = String;
    }
    type Alias = <&'static () as Wire>::Owned;
    #[derive(OpenRtbFieldMetadata)]
    struct Projected {
        direct: <&'static () as Wire>::Owned,
        alias: Alias,
    }
    let fields = Projected::MODEL.expect("compiled model").fields;
    assert_eq!(fields.len(), 2);
    for field in fields {
        assert_eq!(field.storage, Storage::Typed);
        assert!(field.child.is_none());
    }
    let owned = Projected {
        direct: "direct".to_owned(),
        alias: "alias".to_owned(),
    };
    assert_eq!(
        (owned.direct.as_str(), owned.alias.as_str()),
        ("direct", "alias")
    );
}

const REVIEWED_DIRECTORY: &str = "rust-1.100.1";
const PASS_CASES: [&str; 5] = [
    "tests/conformance/pass/aliases.rs",
    "tests/conformance/pass/cfg_and_renames.rs",
    "tests/conformance/pass/raw_aliases_and_projection.rs",
    "tests/conformance/pass/relocated_models.rs",
    "tests/conformance/pass/shadow_and_projection.rs",
];
const CANONICAL_FAIL_CASES: [&str; 16] = [
    "tests/conformance/fail/alias_cycle.rs",
    "tests/conformance/fail/boxed_map_flatten.rs",
    "tests/conformance/fail/cfg_layout_disagreement.rs",
    "tests/conformance/fail/directional_rename.rs",
    "tests/conformance/fail/duplicate_catch_all.rs",
    "tests/conformance/fail/duplicate_field.rs",
    "tests/conformance/fail/generic.rs",
    "tests/conformance/fail/json_field_map_flatten.rs",
    "tests/conformance/fail/raw_value_flatten.rs",
    "tests/conformance/fail/target_disagreement.rs",
    "tests/conformance/fail/typed_map.rs",
    "tests/conformance/fail/typed_struct_flatten.rs",
    "tests/conformance/fail/undefined_type_macro.rs",
    "tests/conformance/fail/unknown_option.rs",
    "tests/conformance/fail/unsupported_shape.rs",
    "tests/conformance/fail/wrapped_map.rs",
];
const VERSIONED_FAIL_CASES: [&str; 5] = [
    "tests/conformance/fail/borrowed_field.rs",
    "tests/conformance/fail/malformed_source.rs",
    "tests/conformance/fail/string_map_flatten.rs",
    "tests/conformance/fail/unknown_type.rs",
    "tests/conformance/fail/unsupported_sequences.rs",
];

fn exact_fixture_roster(actual: &[String], expected: &[String]) -> Result<(), &'static str> {
    let actual_names: BTreeSet<_> = actual.iter().collect();
    let expected_names: BTreeSet<_> = expected.iter().collect();
    if actual_names.len() != actual.len() || expected_names.len() != expected.len() {
        return Err("duplicate compiler fixture");
    }
    if expected.is_empty() || actual_names != expected_names {
        return Err("compiler fixture roster differs");
    }
    Ok(())
}

fn fixture_directory(path: &Path) -> Result<(), &'static str> {
    if !fs::symlink_metadata(path)
        .map_err(|_error| "compiler fixture directory metadata failed")?
        .is_dir()
    {
        return Err("compiler fixture directory is not a normal directory");
    }
    Ok(())
}

fn fixture_regular(path: &Path) -> Result<(), &'static str> {
    if !fs::symlink_metadata(path)
        .map_err(|_error| "compiler fixture metadata failed")?
        .is_file()
    {
        return Err("compiler fixture is not a regular file");
    }
    Ok(())
}

fn fixture_bytes(path: &Path) -> Result<Vec<u8>, &'static str> {
    fixture_regular(path)?;
    fs::read(path).map_err(|_error| "compiler fixture read failed")
}

fn fixture_roster(
    directory: &Path,
    expected_files: &[String],
    expected_directories: &[&str],
) -> Result<(), &'static str> {
    fixture_directory(directory)?;
    let expected: Vec<_> = expected_files
        .iter()
        .cloned()
        .chain(expected_directories.iter().map(|name| (*name).to_owned()))
        .collect();
    let mut actual = Vec::new();
    for result in read_dir(directory).map_err(|_error| "compiler fixture listing failed")? {
        let entry = result.map_err(|_error| "compiler fixture entry failed")?;
        let name = entry
            .file_name()
            .into_string()
            .map_err(|_error| "compiler fixture name is not UTF-8")?;
        if expected_directories.contains(&name.as_str()) {
            fixture_directory(&entry.path())?;
        } else {
            fixture_regular(&entry.path())?;
        }
        if actual.len() >= expected.len() {
            return Err("compiler fixture roster differs");
        }
        actual.push(name);
    }
    exact_fixture_roster(&actual, &expected)
}

fn fixture_source_matches(canonical: &[u8], versioned: &[u8]) -> Result<(), &'static str> {
    if canonical != versioned {
        return Err("versioned compiler source differs");
    }
    Ok(())
}

fn fixture_tool_selection(tools: &str) -> Result<(), &'static str> {
    let reviewed = REVIEWED_DIRECTORY
        .strip_prefix("rust-")
        .expect("fixed reviewed compiler directory");
    let mut selections = tools.lines().filter_map(|line| {
        let mut words = line.split_whitespace();
        (words.next() == Some("rust")).then(|| (words.next(), words.next()))
    });
    match (selections.next(), selections.next()) {
        (Some((Some(release), None)), None) if release == reviewed => Ok(()),
        _ => Err("compiler fixture tool selection differs"),
    }
}

fn fixture_name(case: &str) -> &str {
    Path::new(case).file_name().unwrap().to_str().unwrap()
}

fn fixture_pairs(cases: impl Iterator<Item = &'static str>) -> Vec<String> {
    cases
        .flat_map(|case| {
            [
                Path::new(case).to_owned(),
                Path::new(case).with_extension("stderr"),
            ]
        })
        .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
        .collect()
}

fn verify_compiler_fixtures(root: &Path) -> Result<(), &'static str> {
    let tools = fixture_bytes(&root.join("../../.tool-versions"))?;
    fixture_tool_selection(
        str::from_utf8(&tools).map_err(|_error| "compiler tool selection is not UTF-8")?,
    )?;
    fixture_directory(&root.join("tests"))?;
    let directory = root.join("tests/conformance");
    fixture_directory(&directory)?;
    let pass: Vec<_> = PASS_CASES
        .iter()
        .map(|case| fixture_name(case).to_owned())
        .collect();
    fixture_roster(&directory.join("pass"), &pass, &["relocation"])?;
    // The unchanged relocated_models case uses this ordinary module context.
    let relocation = directory.join("pass/relocation");
    fixture_roster(&relocation, &["mod.rs".to_owned()], &["relocated"])?;
    fixture_roster(
        &relocation.join("relocated"),
        &["mod.rs".to_owned(), "placement.rs".to_owned()],
        &[],
    )?;
    let original = fixture_pairs(CANONICAL_FAIL_CASES.into_iter().chain(VERSIONED_FAIL_CASES));
    fixture_roster(&directory.join("fail"), &original, &[])?;
    fixture_directory(&directory.join(REVIEWED_DIRECTORY))?;
    let versioned = directory.join(REVIEWED_DIRECTORY).join("fail");
    let expected = fixture_pairs(VERSIONED_FAIL_CASES.into_iter());
    fixture_roster(&versioned, &expected, &[])?;
    for case in VERSIONED_FAIL_CASES {
        fixture_source_matches(
            &fixture_bytes(&root.join(case))?,
            &fixture_bytes(&versioned.join(fixture_name(case)))?,
        )?;
    }
    Ok(())
}

#[test]
fn compiler_accepts_supported_models_and_refuses_unsupported_models() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    verify_compiler_fixtures(root).expect("closed reviewed compiler fixtures");
    assert_eq!(PASS_CASES.len(), 5);
    assert_eq!(CANONICAL_FAIL_CASES.len(), 16);
    assert_eq!(VERSIONED_FAIL_CASES.len(), 5);
    let cases = TestCases::new();
    for case in PASS_CASES {
        cases.pass(case);
    }
    for case in CANONICAL_FAIL_CASES {
        cases.compile_fail(case);
    }
    for case in VERSIONED_FAIL_CASES {
        cases.compile_fail(
            Path::new("tests/conformance")
                .join(REVIEWED_DIRECTORY)
                .join("fail")
                .join(fixture_name(case)),
        );
    }
}

#[test]
fn diagnostic_rosters_refuse_missing_foreign_and_duplicate_entries() {
    let expected = vec!["first.rs".to_owned(), "first.stderr".to_owned()];
    assert_eq!(exact_fixture_roster(&expected, &expected), Ok(()));
    let mut missing = expected.clone();
    assert_eq!(missing.pop(), Some("first.stderr".to_owned()));
    assert_eq!(
        exact_fixture_roster(&missing, &expected),
        Err("compiler fixture roster differs")
    );
    let mut foreign = expected.clone();
    foreign.push("foreign.rs".to_owned());
    assert_eq!(
        exact_fixture_roster(&foreign, &expected),
        Err("compiler fixture roster differs")
    );
    assert_eq!(
        exact_fixture_roster(&["first.rs".to_owned(), "first.rs".to_owned()], &expected),
        Err("duplicate compiler fixture")
    );
}

#[test]
fn diagnostic_sources_refuse_independent_byte_changes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for case in VERSIONED_FAIL_CASES {
        let canonical = fixture_bytes(&root.join(case)).unwrap();
        let versioned = fixture_bytes(
            &root
                .join("tests/conformance")
                .join(REVIEWED_DIRECTORY)
                .join("fail")
                .join(fixture_name(case)),
        )
        .unwrap();
        assert_eq!(fixture_source_matches(&canonical, &versioned), Ok(()));
        let mut changed = versioned;
        changed.push(b'\n');
        assert_eq!(
            fixture_source_matches(&canonical, &changed),
            Err("versioned compiler source differs")
        );
    }
}

#[test]
fn diagnostic_tool_selection_refuses_missing_duplicate_and_unmatched_rust() {
    let supported = include_str!("../../../../.tool-versions");
    assert_eq!(fixture_tool_selection(supported), Ok(()));
    assert_eq!(
        supported
            .lines()
            .filter(|line| line.split_whitespace().next() == Some("rust"))
            .count(),
        1
    );
    let absent = supported
        .lines()
        .filter(|line| line.split_whitespace().next() != Some("rust"))
        .collect::<Vec<_>>()
        .join("\n");
    let reviewed = REVIEWED_DIRECTORY.strip_prefix("rust-").unwrap();
    for changed in [
        absent,
        "rust fictional\n".to_owned(),
        "rust\n".to_owned(),
        format!("{supported}\nrust {reviewed}\n"),
        format!("rust {reviewed} extra\n"),
    ] {
        assert_eq!(
            fixture_tool_selection(&changed),
            Err("compiler fixture tool selection differs")
        );
    }
}

#[cfg(unix)]
struct OwnedFixtureDirectory(PathBuf);

#[cfg(unix)]
impl Drop for OwnedFixtureDirectory {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove only this test's exclusively created directory");
    }
}

#[cfg(unix)]
fn materialize_fixture_guard_context(root: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    fs::create_dir_all(root).unwrap();
    fs::write(
        root.join("../../.tool-versions"),
        fixture_bytes(&source.join("../../.tool-versions")).unwrap(),
    )
    .unwrap();
    let mut files: Vec<_> = PASS_CASES.into_iter().map(PathBuf::from).collect();
    for case in CANONICAL_FAIL_CASES.into_iter().chain(VERSIONED_FAIL_CASES) {
        files.push(PathBuf::from(case));
        files.push(Path::new(case).with_extension("stderr"));
    }
    for case in VERSIONED_FAIL_CASES {
        let path = Path::new("tests/conformance")
            .join(REVIEWED_DIRECTORY)
            .join("fail")
            .join(fixture_name(case));
        files.push(path.with_extension("stderr"));
        files.push(path);
    }
    files.extend(
        [
            "tests/conformance/pass/relocation/mod.rs",
            "tests/conformance/pass/relocation/relocated/mod.rs",
            "tests/conformance/pass/relocation/relocated/placement.rs",
        ]
        .into_iter()
        .map(PathBuf::from),
    );
    assert_eq!(
        files.len(),
        60,
        "closed original/support/versioned fixture data"
    );
    for relative in files {
        let destination = root.join(&relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::write(destination, fixture_bytes(&source.join(relative)).unwrap()).unwrap();
    }
}

#[cfg(unix)]
#[test]
#[expect(
    clippy::create_dir,
    reason = "the test must fail rather than reuse an existing directory"
)]
fn diagnostic_fixture_ancestors_refuse_symlink_aliases() {
    let temporary = temp_dir().join(format!("auctioneer-ui-ancestors-{}", process::id()));
    fs::create_dir(&temporary).unwrap();
    let directory = OwnedFixtureDirectory(temporary);
    let root = directory.0.join("workspace/crates/macros");
    materialize_fixture_guard_context(&root);
    assert_eq!(verify_compiler_fixtures(&root), Ok(()));
    let mut observed = Vec::new();
    for (ancestor, saved) in [
        ("tests", "saved-tests"),
        ("tests/conformance", "tests/saved-conformance"),
    ] {
        assert_eq!(verify_compiler_fixtures(&root), Ok(()));
        let path = root.join(ancestor);
        let retained = root.join(saved);
        assert_eq!(fixture_directory(&path), Ok(()));
        fs::rename(&path, &retained).unwrap();
        symlink(&retained, &path).unwrap();
        assert!(
            fs::symlink_metadata(&path)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        observed.push((ancestor, verify_compiler_fixtures(&root)));
        fs::remove_file(&path).unwrap();
        fs::rename(&retained, &path).unwrap();
        assert_eq!(verify_compiler_fixtures(&root), Ok(()));
    }
    assert_eq!(
        observed,
        [
            (
                "tests",
                Err("compiler fixture directory is not a normal directory")
            ),
            (
                "tests/conformance",
                Err("compiler fixture directory is not a normal directory")
            ),
        ]
    );
}

#[cfg(unix)]
#[test]
#[expect(
    clippy::create_dir,
    reason = "the test must fail rather than reuse an existing directory"
)]
fn diagnostic_files_refuse_symlinks_and_nonregular_inputs() {
    let path = temp_dir().join(format!("auctioneer-ui-guard-{}", process::id()));
    fs::create_dir(&path).unwrap();
    let directory = OwnedFixtureDirectory(path);
    let regular = directory.0.join("regular");
    fs::write(&regular, b"owned regular fixture").unwrap();
    assert_eq!(fixture_bytes(&regular).unwrap(), b"owned regular fixture");
    assert_eq!(fixture_directory(&directory.0), Ok(()));
    assert_eq!(
        fixture_roster(&directory.0, &["regular".to_owned()], &[]),
        Ok(())
    );
    let child = directory.0.join("child");
    fs::create_dir(&child).unwrap();
    assert!(child.is_dir());
    assert_eq!(
        fixture_roster(&directory.0, &["regular".to_owned()], &["child"]),
        Ok(())
    );
    assert_eq!(
        fixture_roster(&directory.0, &["regular".to_owned()], &[]),
        Err("compiler fixture is not a regular file")
    );
    let alias = directory.0.join("alias");
    symlink(&regular, &alias).unwrap();
    assert_eq!(
        fixture_bytes(&alias),
        Err("compiler fixture is not a regular file")
    );
    assert_eq!(
        fixture_roster(&directory.0, &["regular".to_owned()], &["child"]),
        Err("compiler fixture is not a regular file")
    );
    assert_eq!(
        fixture_bytes(&directory.0),
        Err("compiler fixture is not a regular file")
    );
    assert!(
        fs::symlink_metadata(&alias)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    fs::remove_file(&alias).unwrap();
    assert_eq!(
        fixture_roster(&directory.0, &["regular".to_owned()], &["child"]),
        Ok(())
    );
    let directory_alias = directory.0.join("directory-alias");
    symlink(&directory.0, &directory_alias).unwrap();
    assert_eq!(
        fixture_directory(&directory_alias),
        Err("compiler fixture directory is not a normal directory")
    );
    assert_eq!(
        fixture_roster(
            &directory.0,
            &["regular".to_owned()],
            &["child", "directory-alias"],
        ),
        Err("compiler fixture directory is not a normal directory")
    );
    assert_eq!(
        fixture_directory(&regular),
        Err("compiler fixture directory is not a normal directory")
    );
}
