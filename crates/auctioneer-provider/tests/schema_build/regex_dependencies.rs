//! Resolved source context from the existing offline, locked metadata owner.

use super::{cargo, root, schema_regex_vendor, successful};
use serde_json::Value;
use sha2::{Digest as _, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;
use toml::Value as Toml;

const REFUSAL: &str = "metadata does not resolve the engine's locked regex-syntax";
const SYNTAX_VERSION: &str = "0.8.12";
const SYNTAX_SOURCE: &str = "registry+https://github.com/rust-lang/crates.io-index";
const SYNTAX_CHECKSUM: &str = "d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6";

#[derive(Eq, PartialEq)]
pub struct ResolvedRegexDependencies {
    engine_source: schema_regex_vendor::VerifiedSource,
    engine_features: Vec<String>,
    syntax_root: PathBuf,
    metadata: Vec<u8>,
    lock: String,
}

impl fmt::Debug for ResolvedRegexDependencies {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ResolvedRegexDependencies")
            .field("engine_source", &self.engine_source())
            .field("engine_features", &self.engine_features())
            .field("syntax_root", &self.syntax_root())
            .finish_non_exhaustive()
    }
}

/// Registry DATA projected from retained inputs, not premise applicability or source authority.
#[derive(Debug, Eq, PartialEq)]
pub struct RegistryProjection {
    pub packages: BTreeMap<String, RegistryPackage>,
    pub lock_sha256: String,
}

/// One package's resolved DATA; no frozen-version or downloaded-source verification is implied.
#[derive(Debug, Eq, PartialEq)]
pub struct RegistryPackage {
    pub package_id: String,
    pub version: String,
    pub source: String,
    pub checksum: String,
    pub features: BTreeSet<String>,
}

/// Typed refusals for registry DATA extraction.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegistryRefusal {
    Metadata,
    Lock,
    Binding,
    Package(&'static str),
    Features(&'static str),
    Edge(&'static str, &'static str),
}

impl ResolvedRegexDependencies {
    /// Retained input DATA, not a new verification or premise approval.
    pub fn engine_source(&self) -> &schema_regex_vendor::VerifiedSource {
        &self.engine_source
    }

    pub fn engine_features(&self) -> &[String] {
        &self.engine_features
    }

    pub fn syntax_root(&self) -> &Path {
        &self.syntax_root
    }

    pub fn into_engine_features(self) -> Vec<String> {
        self.engine_features
    }

    /// Extracts registry DATA from the retained inputs bound to `manifest`.
    /// This does not verify downloaded source or frozen premise applicability.
    ///
    /// # Errors
    /// Refuses malformed or ambiguous inputs, a stale lock witness, invalid
    /// features or checksums, and non-exact helper edges.
    pub fn registry(&self, manifest: &Value) -> Result<RegistryProjection, RegistryRefusal> {
        self.project_registry(
            manifest,
            &[
                "serde",
                "serde_core",
                "serde_json",
                "itoa",
                "zmij",
                "uuid-simd",
                "vsimd",
            ],
            &[
                ("serde", "serde_core"),
                ("serde_json", "serde_core"),
                ("serde_json", "itoa"),
                ("serde_json", "zmij"),
                ("uuid-simd", "vsimd"),
            ],
        )
    }

    /// Extracts the six N1/U1 runtime packages and their exact direct edges.
    /// Uses the same retained metadata, lock and manifest binding as `registry`;
    /// package identities and features remain DATA, not premise approval.
    ///
    /// # Errors
    /// Refuses malformed or ambiguous inputs, a stale lock witness, invalid
    /// features or checksums, and non-exact runtime helper edges.
    pub fn helper_runtime_registry(
        &self,
        manifest: &Value,
    ) -> Result<RegistryProjection, RegistryRefusal> {
        self.project_registry(
            manifest,
            &[
                "jsonschema",
                "jsonschema-value",
                "num-traits",
                "outref",
                "serde_json",
                "uuid-simd",
            ],
            &[
                ("jsonschema", "jsonschema-value"),
                ("jsonschema-value", "num-traits"),
                ("jsonschema-value", "serde_json"),
                ("uuid-simd", "outref"),
            ],
        )
    }

    /// Retrieves one retained metadata row by its exact projected opaque ID.
    /// This fact supplies the manifest to the existing source authenticator.
    pub(crate) fn registry_source_package(&self, id: &str) -> Result<Value, RegistryRefusal> {
        let metadata: Value =
            serde_json::from_slice(&self.metadata).map_err(|_error| RegistryRefusal::Metadata)?;
        let rows = metadata["packages"]
            .as_array()
            .ok_or(RegistryRefusal::Metadata)?;
        verify_registry_ids(rows)?;
        let mut matching = rows.iter().filter(|row| row["id"].as_str() == Some(id));
        let row = matching.next().ok_or(RegistryRefusal::Metadata)?;
        if matching.next().is_some() {
            return Err(RegistryRefusal::Metadata);
        }
        Ok(row.clone())
    }

    /// Retained provider metadata with its unconditional normal serde/JSON routes.
    /// Build/dev routes do not establish a production consumer edge.
    pub(crate) fn response_consumer_package(
        &self,
        projection: &RegistryProjection,
    ) -> Result<Value, RegistryRefusal> {
        const OWNER: &str = "auctioneer-provider";
        let metadata: Value =
            serde_json::from_slice(&self.metadata).map_err(|_error| RegistryRefusal::Metadata)?;
        let packages = metadata["packages"]
            .as_array()
            .ok_or(RegistryRefusal::Metadata)?;
        let nodes = metadata["resolve"]["nodes"]
            .as_array()
            .ok_or(RegistryRefusal::Metadata)?;
        verify_registry_ids(packages)?;
        verify_registry_ids(nodes)?;
        let mut matching = packages.iter().filter(|row| row["name"] == OWNER);
        let package = matching.next().ok_or(RegistryRefusal::Package(OWNER))?;
        if matching.next().is_some() || !package.get("source").is_some_and(Value::is_null) {
            return Err(RegistryRefusal::Package(OWNER));
        }
        let id = package["id"].as_str().ok_or(RegistryRefusal::Metadata)?;
        let mut normal = registry_node(nodes, id, OWNER)?.clone();
        for edge in normal["deps"]
            .as_array_mut()
            .ok_or(RegistryRefusal::Metadata)?
        {
            let kinds = edge["dep_kinds"]
                .as_array_mut()
                .ok_or(RegistryRefusal::Metadata)?;
            for kind in kinds.iter() {
                let fields = kind.as_object().ok_or(RegistryRefusal::Metadata)?;
                if fields.len() != 2
                    || !fields.get("kind").is_some_and(|value| {
                        value.is_null() || matches!(value.as_str(), Some("build" | "dev"))
                    })
                    || !fields
                        .get("target")
                        .is_some_and(|value| value.is_null() || value.is_string())
                {
                    return Err(RegistryRefusal::Metadata);
                }
            }
            kinds.retain(|kind| kind["kind"].is_null());
        }
        for helper in ["serde", "serde_json"] {
            let selected = projection
                .packages
                .get(helper)
                .ok_or(RegistryRefusal::Package(helper))?;
            verify_registry_edge(&normal, OWNER, helper, &selected.package_id)?;
        }
        Ok(package.clone())
    }

    fn project_registry(
        &self,
        manifest: &Value,
        names: &[&'static str],
        edges: &[(&'static str, &'static str)],
    ) -> Result<RegistryProjection, RegistryRefusal> {
        let lock_sha256 = hex::encode(Sha256::digest(self.lock.as_bytes()));
        bind_registry_lock(manifest, &lock_sha256)?;
        let metadata: Value =
            serde_json::from_slice(&self.metadata).map_err(|_error| RegistryRefusal::Metadata)?;
        let packages = metadata
            .get("packages")
            .and_then(Value::as_array)
            .ok_or(RegistryRefusal::Metadata)?;
        let nodes = metadata
            .pointer("/resolve/nodes")
            .and_then(Value::as_array)
            .ok_or(RegistryRefusal::Metadata)?;
        verify_registry_ids(packages)?;
        verify_registry_ids(nodes)?;
        let lock: Toml = toml::from_str(&self.lock).map_err(|_error| RegistryRefusal::Lock)?;
        let locked = lock
            .get("package")
            .and_then(Toml::as_array)
            .ok_or(RegistryRefusal::Lock)?;
        let mut projection = BTreeMap::new();
        for &name in names {
            let package = registry_package(packages, nodes, locked, name)?;
            projection.insert(name.to_owned(), package);
        }
        for &(parent, helper) in edges {
            let parent_package = projection
                .get(parent)
                .ok_or(RegistryRefusal::Package(parent))?;
            let helper_package = projection
                .get(helper)
                .ok_or(RegistryRefusal::Package(helper))?;
            let node = registry_node(nodes, &parent_package.package_id, parent)?;
            verify_registry_edge(node, parent, helper, &helper_package.package_id)?;
        }
        Ok(RegistryProjection {
            packages: projection,
            lock_sha256,
        })
    }
}

fn bind_registry_lock(manifest: &Value, digest: &str) -> Result<(), RegistryRefusal> {
    let inputs = manifest
        .pointer("/identity/inputs")
        .and_then(Value::as_array)
        .ok_or(RegistryRefusal::Binding)?;
    let mut candidates = inputs.iter().filter(|input| {
        input.get("kind").and_then(Value::as_str) == Some("Lockfile")
            || input.get("id").and_then(Value::as_str) == Some("Cargo.lock")
    });
    let input = candidates.next().ok_or(RegistryRefusal::Binding)?;
    if candidates.next().is_some()
        || input.get("kind").and_then(Value::as_str) != Some("Lockfile")
        || input.get("id").and_then(Value::as_str) != Some("Cargo.lock")
        || input.get("sha256").and_then(Value::as_str) != Some(digest)
    {
        return Err(RegistryRefusal::Binding);
    }
    Ok(())
}

fn verify_registry_ids(rows: &[Value]) -> Result<(), RegistryRefusal> {
    let mut ids = BTreeSet::new();
    for row in rows {
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .ok_or(RegistryRefusal::Metadata)?;
        if !ids.insert(id) {
            return Err(RegistryRefusal::Metadata);
        }
    }
    Ok(())
}

fn registry_node<'a>(
    nodes: &'a [Value],
    id: &str,
    name: &'static str,
) -> Result<&'a Value, RegistryRefusal> {
    nodes
        .iter()
        .find(|node| node.get("id").and_then(Value::as_str) == Some(id))
        .ok_or(RegistryRefusal::Features(name))
}

fn registry_package(
    packages: &[Value],
    nodes: &[Value],
    locked: &[Toml],
    name: &'static str,
) -> Result<RegistryPackage, RegistryRefusal> {
    let refusal = RegistryRefusal::Package(name);
    let mut matching = packages
        .iter()
        .filter(|package| package.get("name").and_then(Value::as_str) == Some(name));
    let package = matching.next().ok_or(refusal)?;
    if matching.next().is_some() {
        return Err(refusal);
    }
    let package_id = package
        .get("id")
        .and_then(Value::as_str)
        .ok_or(RegistryRefusal::Metadata)?;
    let version = package
        .get("version")
        .and_then(Value::as_str)
        .filter(|version| !version.is_empty())
        .ok_or(refusal)?;
    let source = package
        .get("source")
        .and_then(Value::as_str)
        .filter(|source| source.starts_with("registry+"))
        .ok_or(refusal)?;
    let mut matching_locked = locked.iter().filter(|row| {
        row.get("name").and_then(Toml::as_str) == Some(name)
            && row.get("version").and_then(Toml::as_str) == Some(version)
            && row.get("source").and_then(Toml::as_str) == Some(source)
    });
    let row = matching_locked.next().ok_or(refusal)?;
    if matching_locked.next().is_some() {
        return Err(refusal);
    }
    let checksum = row
        .get("checksum")
        .and_then(Toml::as_str)
        .filter(|checksum| {
            checksum.len() == 64_usize && checksum.as_bytes().iter().all(u8::is_ascii_hexdigit)
        })
        .ok_or(refusal)?;
    let node = registry_node(nodes, package_id, name)?;
    let features = registry_features(node, name)?;
    Ok(RegistryPackage {
        package_id: package_id.to_owned(),
        version: version.to_owned(),
        source: source.to_owned(),
        checksum: checksum.to_owned(),
        features,
    })
}

fn registry_features(
    node: &Value,
    name: &'static str,
) -> Result<BTreeSet<String>, RegistryRefusal> {
    let refusal = RegistryRefusal::Features(name);
    let features = node
        .get("features")
        .and_then(Value::as_array)
        .ok_or(refusal)?;
    let mut unique = BTreeSet::new();
    for value in features {
        let feature = value
            .as_str()
            .filter(|feature| !feature.is_empty())
            .ok_or(refusal)?;
        if !unique.insert(feature) {
            return Err(refusal);
        }
    }
    Ok(unique.into_iter().map(str::to_owned).collect())
}

fn verify_registry_edge(
    node: &Value,
    parent: &'static str,
    helper: &'static str,
    expected_id: &str,
) -> Result<(), RegistryRefusal> {
    let refusal = RegistryRefusal::Edge(parent, helper);
    let deps = node.get("deps").and_then(Value::as_array).ok_or(refusal)?;
    // Cargo normalizes dependency names, not registry package names or IDs.
    let dependency_name = helper.replace('-', "_");
    let mut candidates = deps.iter().filter(|edge| {
        edge.get("name").and_then(Value::as_str) == Some(dependency_name.as_str())
            || edge.get("pkg").and_then(Value::as_str) == Some(expected_id)
    });
    let edge = candidates.next().ok_or(refusal)?;
    if candidates.next().is_some()
        || edge.get("name").and_then(Value::as_str) != Some(dependency_name.as_str())
        || edge.get("pkg").and_then(Value::as_str) != Some(expected_id)
    {
        return Err(refusal);
    }
    let kinds = edge
        .get("dep_kinds")
        .and_then(Value::as_array)
        .ok_or(refusal)?;
    let [kind] = kinds.as_slice() else {
        return Err(refusal);
    };
    let fields = kind.as_object().ok_or(refusal)?;
    if fields.len() != 2_usize
        || !fields.get("kind").is_some_and(Value::is_null)
        || !fields.get("target").is_some_and(Value::is_null)
    {
        return Err(refusal);
    }
    Ok(())
}

pub fn resolved_regex_dependencies(
    source: &schema_regex_vendor::VerifiedSource,
) -> Result<ResolvedRegexDependencies, String> {
    let workspace = root();
    let lock = fs::read_to_string(workspace.join("Cargo.lock"))
        .map_err(|error| format!("resolved regex-syntax lockfile: {error}"))?;
    let metadata = successful(
        cargo(&workspace).args(["metadata", "--offline", "--locked", "--format-version", "1"]),
        Duration::from_secs(60_u64),
    )?;
    let dependencies = parse(&metadata.stdout, source, &lock)?;
    let canonical = fs::canonicalize(&dependencies.syntax_root)
        .map_err(|_error| "resolved regex-syntax source missing")?;
    if canonical != dependencies.syntax_root {
        return Err("resolved regex-syntax source is not canonical".into());
    }
    Ok(dependencies)
}

fn verify_syntax_lock(lock: &str) -> Result<(), String> {
    let Ok(document) = toml::from_str::<Toml>(lock) else {
        return Err(REFUSAL.into());
    };
    let packages = document
        .get("package")
        .and_then(Toml::as_array)
        .ok_or(REFUSAL)?;
    let matching = packages
        .iter()
        .filter(|package| package.get("name").and_then(Toml::as_str) == Some("regex-syntax"))
        .collect::<Vec<_>>();
    let [syntax] = matching.as_slice() else {
        return Err(REFUSAL.into());
    };
    for (field, expected) in [
        ("version", SYNTAX_VERSION),
        ("source", SYNTAX_SOURCE),
        ("checksum", SYNTAX_CHECKSUM),
    ] {
        if syntax.get(field).and_then(Toml::as_str) != Some(expected) {
            return Err(REFUSAL.into());
        }
    }
    Ok(())
}

fn parse(
    bytes: &[u8],
    source: &schema_regex_vendor::VerifiedSource,
    lock: &str,
) -> Result<ResolvedRegexDependencies, String> {
    let engine_features = schema_regex_vendor::verify_metadata(bytes, &source.canonical_root)?;
    verify_syntax_lock(lock)?;
    let refused = REFUSAL;
    let document: Value = serde_json::from_slice(bytes).map_err(|_error| refused)?;
    let packages = document["packages"].as_array().ok_or(refused)?;
    let candidates = packages
        .iter()
        .filter(|package| package["name"] == "regex-syntax")
        .collect::<Vec<_>>();
    let [syntax] = candidates.as_slice() else {
        return Err(refused.into());
    };
    if syntax["version"] != SYNTAX_VERSION || syntax["source"] != SYNTAX_SOURCE {
        return Err(refused.into());
    }
    let manifest = Path::new(syntax["manifest_path"].as_str().ok_or(refused)?);
    if !manifest.is_absolute()
        || manifest.file_name().is_none_or(|name| name != "Cargo.toml")
        || manifest
            .components()
            .any(|part| !matches!(part, Component::RootDir | Component::Normal(_)))
    {
        return Err(refused.into());
    }
    let syntax_root = manifest.parent().ok_or(refused)?.to_owned();
    if syntax_root.join("Cargo.toml").as_os_str() != manifest.as_os_str() {
        return Err(refused.into());
    }
    let syntax_id = syntax["id"]
        .as_str()
        .filter(|id| !id.is_empty())
        .ok_or(refused)?;
    let engine = packages
        .iter()
        .find(|package| package["name"] == "regex-automata")
        .ok_or(refused)?;
    let nodes = document["resolve"]["nodes"].as_array().ok_or(refused)?;
    if nodes.iter().filter(|node| node["id"] == syntax_id).count() != 1_usize {
        return Err(refused.into());
    }
    let node = nodes
        .iter()
        .find(|node| node["id"] == engine["id"])
        .ok_or(refused)?;
    let edges = node["deps"]
        .as_array()
        .ok_or(refused)?
        .iter()
        .filter(|edge| edge["name"] == "regex_syntax" || edge["pkg"] == syntax_id)
        .collect::<Vec<_>>();
    let [edge] = edges.as_slice() else {
        return Err(refused.into());
    };
    if edge["name"] != "regex_syntax"
        || edge["pkg"] != syntax_id
        || !edge["dep_kinds"].as_array().is_some_and(|kinds| {
            kinds.iter().any(|kind| {
                kind.get("kind").is_some_and(Value::is_null)
                    && kind.get("target").is_some_and(Value::is_null)
            })
        })
    {
        return Err(refused.into());
    }
    Ok(ResolvedRegexDependencies {
        engine_source: source.clone(),
        engine_features,
        syntax_root,
        metadata: bytes.to_vec(),
        lock: lock.to_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema_build::RegistryProjection;
    use serde_json::json;
    use sha2::Sha256;

    fn fixture() -> Value {
        json!({"packages":[
            {"name":"regex-automata","version":"0.4.19","source":null,
                "manifest_path":"/fake/vendor/regex-automata/Cargo.toml","id":"engine"},
            {"name":"regex-syntax","version":"0.8.12",
                "source":"registry+https://github.com/rust-lang/crates.io-index",
                "manifest_path":"/fake/registry/regex-syntax-0.8.12/Cargo.toml","id":"syntax"}],
            "resolve":{"nodes":[
                {"id":"engine","features":schema_regex_vendor::FEATURES,
                    "deps":[{"name":"regex_syntax","pkg":"syntax","dep_kinds":[{"kind":null,"target":null}]}]},
                {"id":"syntax","features":["std","unicode"],"deps":[]}]}})
    }

    fn lock_fixture() -> Value {
        json!({"version":4_u32,"package":[{
            "name":"regex-syntax","version":"0.8.12",
            "source":"registry+https://github.com/rust-lang/crates.io-index",
            "checksum":"d902046e6a28a1e4c3cab97258a0ce11e994903f01c2d97a9447a0b3df85f4f6"
        }]})
    }

    fn inspect_with_lock(value: &Value, lock: &str) -> Result<ResolvedRegexDependencies, String> {
        parse(
            &serde_json::to_vec(value).map_err(|error| error.to_string())?,
            &source_fixture(),
            lock,
        )
    }

    fn source_fixture() -> schema_regex_vendor::VerifiedSource {
        schema_regex_vendor::VerifiedSource {
            canonical_root: PathBuf::from("/fake/vendor/regex-automata"),
            archive_sha256: "41d60ef07df457506a0a1a2073112eb4aae5733dbd2813c3da77d1b0fd441158"
                .into(),
            patch_sha256: "5d853f05430eda9b9e80fb1f359cddce730dcf86a61be32efa2605a46702e020".into(),
            tree_sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into(),
        }
    }

    #[test]
    fn resolved_source_identity_is_not_discarded() {
        let metadata = serde_json::to_vec(&fixture()).unwrap();
        let lock = toml::to_string(&lock_fixture()).unwrap();
        let source = source_fixture();
        let original = parse(&metadata, &source, &lock).unwrap();
        let mut retained = Vec::new();
        for field in ["archive", "patch", "tree"] {
            let mut changed = source.clone();
            let digest = match field {
                "archive" => &mut changed.archive_sha256,
                "patch" => &mut changed.patch_sha256,
                _ => &mut changed.tree_sha256,
            };
            *digest = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".into();
            assert_ne!(source, changed);
            assert_eq!(source.canonical_root, changed.canonical_root);
            retained.push(original != parse(&metadata, &changed, &lock).unwrap());
        }
        // Same metadata and path must not erase three independent input identities.
        assert_eq!(retained, [true, true, true]);
    }

    fn inspect(value: &Value) -> Result<ResolvedRegexDependencies, String> {
        let lock = toml::to_string(&lock_fixture()).map_err(|error| error.to_string())?;
        inspect_with_lock(value, &lock)
    }

    fn registry_fixture() -> (Value, Value) {
        let mut metadata = fixture();
        let packages = json!([
            {"name":"serde","id":"fake-serde-id","version":"1.0.229"},
            {"name":"serde_core","id":"fake-serde_core-id","version":"1.0.229"},
            {"name":"serde_json","id":"serde-json-id","version":"1.0.150"},
            {"name":"itoa","id":"itoa-id","version":"1.0.19"},
            {"name":"zmij","id":"zmij-id","version":"1.0.23"},
            {"name":"uuid-simd","id":"uuid-id","version":"0.8.0"},
            {"name":"vsimd","id":"vsimd-id","version":"0.8.0"},
            {"name":"unrelated","id":"unrelated-id","version":"7.0.0"}
        ]);
        for mut package in packages.as_array().unwrap().iter().cloned() {
            package["source"] = json!("registry+https://github.com/rust-lang/crates.io-index");
            metadata["packages"].as_array_mut().unwrap().push(package);
        }
        let nodes = json!([
            {"id":"fake-serde-id","features":["std"],"deps":[
                {"name":"serde_core","pkg":"fake-serde_core-id","dep_kinds":[{"kind":null,"target":null}]}]},
            {"id":"fake-serde_core-id","features":["std"],"deps":[]},
            {"id":"vsimd-id","features":["std","detect","alloc"],"deps":[]},
            {"id":"zmij-id","features":[],"deps":[]},
            {"id":"serde-json-id","features":["std","arbitrary_precision"],"deps":[
                {"name":"serde_core","pkg":"fake-serde_core-id","dep_kinds":[{"kind":null,"target":null}]},
                {"name":"itoa","pkg":"itoa-id","dep_kinds":[{"kind":null,"target":null}]},
                {"name":"zmij","pkg":"zmij-id","dep_kinds":[{"kind":null,"target":null}]}]},
            {"id":"uuid-id","features":["std","default","detect"],"deps":[
                {"name":"vsimd","pkg":"vsimd-id","dep_kinds":[{"kind":null,"target":null}]}]},
            {"id":"itoa-id","features":[],"deps":[]},
            {"id":"unrelated-id","features":[],"deps":[]}
        ]);
        metadata["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .extend(nodes.as_array().unwrap().iter().cloned());
        let mut lock = lock_fixture();
        let locked_packages = json!([
            {"name":"serde","version":"1.0.229","checksum":"1111111111111111111111111111111111111111111111111111111111111111"},
            {"name":"serde_core","version":"1.0.229","checksum":"2222222222222222222222222222222222222222222222222222222222222222"},
            {"name":"vsimd","version":"0.8.0","checksum":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"},
            {"name":"itoa","version":"1.0.19","checksum":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"},
            {"name":"uuid-simd","version":"0.8.0","checksum":"dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"},
            {"name":"serde_json","version":"1.0.150","checksum":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"},
            {"name":"zmij","version":"1.0.23","checksum":"cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"}
        ]);
        for mut package in locked_packages.as_array().unwrap().iter().cloned() {
            package["source"] = json!("registry+https://github.com/rust-lang/crates.io-index");
            lock["package"].as_array_mut().unwrap().push(package);
        }
        (metadata, lock)
    }

    fn fixture_row_mut<'a>(rows: &'a mut Value, key: &str, id: &str) -> &'a mut Value {
        rows.as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|row| row[key] == id)
            .unwrap()
    }

    fn registry_manifest(lock: &str) -> Value {
        json!({"identity":{"inputs":[
            {"kind":"WorkspaceManifest","id":"Cargo.toml","sha256":"unrelated"},
            {"kind":"Lockfile","id":"Cargo.lock","sha256":hex::encode(Sha256::digest(lock.as_bytes()))}
        ]}})
    }

    #[test]
    fn scalar_registry_requires_the_resolved_serde_core_provider_edges() {
        let (mut metadata, mut lock_document) = registry_fixture();
        for name in ["serde", "serde_core"] {
            let id = format!("fake-{name}-id");
            if metadata["packages"]
                .as_array()
                .unwrap()
                .iter()
                .any(|row| row["name"] == name)
            {
                continue;
            }
            metadata["packages"].as_array_mut().unwrap().push(json!({
                "name":name,"id":id,"version":"1.0.229",
                "source":"registry+https://github.com/rust-lang/crates.io-index"
            }));
            metadata["resolve"]["nodes"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "id":id,"features":["std"],"deps":[]
                }));
            lock_document["package"]
                .as_array_mut()
                .unwrap()
                .push(json!({
                    "name":name,"version":"1.0.229",
                    "source":"registry+https://github.com/rust-lang/crates.io-index",
                    "checksum":"ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"
                }));
        }
        for parent in ["serde-json-id", "fake-serde-id"] {
            let edges = fixture_row_mut(&mut metadata["resolve"]["nodes"], "id", parent)["deps"]
                .as_array_mut()
                .unwrap();
            edges.retain(|edge| edge["name"] != "serde_core");
            edges.push(json!({
                "name":"serde_core","pkg":"fake-serde_core-id",
                "dep_kinds":[{"kind":null,"target":null}]
            }));
        }
        let lock = toml::to_string(&lock_document).unwrap();
        let manifest = registry_manifest(&lock);
        let projection = inspect_with_lock(&metadata, &lock)
            .unwrap()
            .registry(&manifest)
            .unwrap();
        assert_eq!(projection.packages.len(), 7);
        assert!(projection.packages.contains_key("serde"));
        assert!(projection.packages.contains_key("serde_core"));
        for (parent, name) in [("serde-json-id", "serde_json"), ("fake-serde-id", "serde")] {
            let mut changed = metadata.clone();
            let edges = fixture_row_mut(&mut changed["resolve"]["nodes"], "id", parent)["deps"]
                .as_array_mut()
                .unwrap();
            let edge = edges
                .iter_mut()
                .find(|edge| edge["name"] == "serde_core")
                .unwrap();
            edge["pkg"] = json!("unrelated-id");
            assert_eq!(
                inspect_with_lock(&changed, &lock)
                    .unwrap()
                    .registry(&manifest),
                Err(RegistryRefusal::Edge(name, "serde_core")),
            );
        }
    }

    fn expected_registry_packages() -> BTreeMap<String, RegistryPackage> {
        // Deliberately independent of the fixture builders and registry().
        [
            (
                "serde",
                "fake-serde-id",
                "1.0.229",
                "1111111111111111111111111111111111111111111111111111111111111111",
                &["std"][..],
            ),
            (
                "serde_core",
                "fake-serde_core-id",
                "1.0.229",
                "2222222222222222222222222222222222222222222222222222222222222222",
                &["std"][..],
            ),
            (
                "serde_json",
                "serde-json-id",
                "1.0.150",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                &["arbitrary_precision", "std"][..],
            ),
            (
                "itoa",
                "itoa-id",
                "1.0.19",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
                &[][..],
            ),
            (
                "zmij",
                "zmij-id",
                "1.0.23",
                "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
                &[][..],
            ),
            (
                "uuid-simd",
                "uuid-id",
                "0.8.0",
                "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
                &["default", "detect", "std"][..],
            ),
            (
                "vsimd",
                "vsimd-id",
                "0.8.0",
                "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
                &["alloc", "detect", "std"][..],
            ),
        ]
        .into_iter()
        .map(|(name, id, version, checksum, features)| {
            (
                name.to_owned(),
                super::super::RegistryPackage {
                    package_id: id.to_owned(),
                    version: version.to_owned(),
                    source: "registry+https://github.com/rust-lang/crates.io-index".to_owned(),
                    checksum: checksum.to_owned(),
                    features: features
                        .iter()
                        .map(|feature| (*feature).to_owned())
                        .collect(),
                },
            )
        })
        .collect()
    }

    #[test]
    fn registry_data_projection_joins_exact_ids_and_reordered_lock_rows() {
        let (metadata, lock_document) = registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let dependencies = inspect_with_lock(&metadata, &lock).unwrap();
        assert_eq!(
            dependencies.metadata,
            serde_json::to_vec(&metadata).unwrap()
        );
        assert_eq!(dependencies.lock, lock);
        let debug = format!("{dependencies:?}");
        assert!(!debug.contains("serde-json-id"));
        assert!(!debug.contains("checksum"));
        let expected: RegistryProjection = RegistryProjection {
            packages: expected_registry_packages(),
            lock_sha256: hex::encode(Sha256::digest(lock.as_bytes())),
        };
        assert_eq!(
            dependencies.registry(&registry_manifest(&lock)),
            Ok(expected)
        );
    }

    fn assert_registry_identity_changes(metadata: &Value, lock: &Value, name: &'static str) {
        let original_lock = toml::to_string(lock).unwrap();
        let original_manifest = registry_manifest(&original_lock);
        for (field, replacement) in [
            ("version", "9.8.7"),
            ("source", "registry+https://example.invalid/other-index"),
            (
                "checksum",
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            ),
        ] {
            let mut changed_metadata = metadata.clone();
            let mut changed_lock = lock.clone();
            fixture_row_mut(&mut changed_lock["package"], "name", name)[field] = json!(replacement);
            if field != "checksum" {
                fixture_row_mut(&mut changed_metadata["packages"], "name", name)[field] =
                    json!(replacement);
            }
            let text = toml::to_string(&changed_lock).unwrap();
            let dependencies = inspect_with_lock(&changed_metadata, &text).unwrap();
            assert_eq!(
                dependencies.registry(&original_manifest),
                Err(RegistryRefusal::Binding),
                "unbound {name}/{field}"
            );
            let mut expected = expected_registry_packages();
            let package = expected.get_mut(name).unwrap();
            match field {
                "version" => package.version = replacement.to_owned(),
                "source" => package.source = replacement.to_owned(),
                _ => package.checksum = replacement.to_owned(),
            }
            assert_eq!(
                dependencies.registry(&registry_manifest(&text)),
                Ok(RegistryProjection {
                    packages: expected,
                    lock_sha256: hex::encode(Sha256::digest(text.as_bytes())),
                }),
                "coherent DATA change {name}/{field}"
            );
            if field != "checksum" {
                assert_eq!(
                    inspect_with_lock(&changed_metadata, &original_lock)
                        .unwrap()
                        .registry(&original_manifest),
                    Err(RegistryRefusal::Package(name)),
                    "metadata-only {name}/{field}"
                );
                assert_eq!(
                    inspect_with_lock(metadata, &text)
                        .unwrap()
                        .registry(&registry_manifest(&text)),
                    Err(RegistryRefusal::Package(name)),
                    "lock-only {name}/{field}"
                );
            }
        }
    }

    fn assert_registry_package_rows(metadata: &Value, lock: &Value, name: &'static str, id: &str) {
        let original_lock = toml::to_string(lock).unwrap();
        let original_manifest = registry_manifest(&original_lock);
        let mut changed = metadata.clone();
        fixture_row_mut(&mut changed["packages"], "name", name)["id"] = json!("replacement-id");
        fixture_row_mut(&mut changed["resolve"]["nodes"], "id", id)["id"] = json!("replacement-id");
        for node in changed["resolve"]["nodes"].as_array_mut().unwrap() {
            for edge in node["deps"].as_array_mut().unwrap() {
                if edge["pkg"] == id {
                    edge["pkg"] = json!("replacement-id");
                }
            }
        }
        let mut expected = expected_registry_packages();
        expected.get_mut(name).unwrap().package_id = "replacement-id".to_owned();
        assert_eq!(
            inspect_with_lock(&changed, &original_lock)
                .unwrap()
                .registry(&original_manifest),
            Ok(RegistryProjection {
                packages: expected,
                lock_sha256: hex::encode(Sha256::digest(original_lock.as_bytes()))
            })
        );
        for mutation in [
            "missing package",
            "duplicate package",
            "multiple versions",
            "missing lock",
            "duplicate lock",
            "nonregistry source",
            "bad checksum",
        ] {
            let mut changed_metadata = metadata.clone();
            let mut changed_lock = lock.clone();
            match mutation {
                "missing package" => changed_metadata["packages"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|row| row["name"] != name),
                "duplicate package" | "multiple versions" => {
                    let mut extra =
                        fixture_row_mut(&mut changed_metadata["packages"], "name", name).clone();
                    extra["id"] = json!("second-id");
                    let mut node =
                        fixture_row_mut(&mut changed_metadata["resolve"]["nodes"], "id", id)
                            .clone();
                    node["id"] = json!("second-id");
                    changed_metadata["resolve"]["nodes"]
                        .as_array_mut()
                        .unwrap()
                        .push(node);
                    if mutation == "multiple versions" {
                        extra["version"] = json!("9.8.7");
                        let mut lock_row =
                            fixture_row_mut(&mut changed_lock["package"], "name", name).clone();
                        lock_row["version"] = json!("9.8.7");
                        changed_lock["package"]
                            .as_array_mut()
                            .unwrap()
                            .push(lock_row);
                    }
                    changed_metadata["packages"]
                        .as_array_mut()
                        .unwrap()
                        .push(extra);
                }
                "missing lock" => changed_lock["package"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|row| row["name"] != name),
                "duplicate lock" => {
                    let extra = fixture_row_mut(&mut changed_lock["package"], "name", name).clone();
                    changed_lock["package"].as_array_mut().unwrap().push(extra);
                }
                "nonregistry source" => {
                    fixture_row_mut(&mut changed_metadata["packages"], "name", name)["source"] =
                        json!("git+https://example.invalid/repository");
                    fixture_row_mut(&mut changed_lock["package"], "name", name)["source"] =
                        json!("git+https://example.invalid/repository");
                }
                _ => {
                    fixture_row_mut(&mut changed_lock["package"], "name", name)["checksum"] =
                        json!("not-sha256");
                }
            }
            let text = toml::to_string(&changed_lock).unwrap();
            assert_eq!(
                inspect_with_lock(&changed_metadata, &text)
                    .unwrap()
                    .registry(&registry_manifest(&text)),
                Err(RegistryRefusal::Package(name)),
                "{name}: {mutation}"
            );
        }
    }

    #[test]
    fn registry_data_identity_drift_distinguishes_facts_binding_and_package_refusals() {
        let (metadata, lock) = registry_fixture();
        for (name, id) in [
            ("serde", "fake-serde-id"),
            ("serde_core", "fake-serde_core-id"),
            ("serde_json", "serde-json-id"),
            ("itoa", "itoa-id"),
            ("zmij", "zmij-id"),
            ("uuid-simd", "uuid-id"),
            ("vsimd", "vsimd-id"),
        ] {
            assert_registry_identity_changes(&metadata, &lock, name);
            assert_registry_package_rows(&metadata, &lock, name, id);
        }
    }

    fn assert_registry_features(metadata: &Value, lock: &str, name: &'static str, id: &str) {
        let manifest = registry_manifest(lock);
        for features in [json!([]), json!(["independent_feature"])] {
            let mut changed = metadata.clone();
            fixture_row_mut(&mut changed["resolve"]["nodes"], "id", id)["features"] =
                features.clone();
            let mut expected = expected_registry_packages();
            expected.get_mut(name).unwrap().features = if features == json!([]) {
                BTreeSet::new()
            } else {
                BTreeSet::from(["independent_feature".to_owned()])
            };
            assert_eq!(
                inspect_with_lock(&changed, lock)
                    .unwrap()
                    .registry(&manifest),
                Ok(RegistryProjection {
                    packages: expected,
                    lock_sha256: hex::encode(Sha256::digest(lock.as_bytes())),
                }),
                "captured features {name}"
            );
        }
        for features in [
            json!(["std", "std"]),
            json!([""]),
            json!([false]),
            json!([null]),
            json!("std"),
            Value::Null,
        ] {
            let mut changed = metadata.clone();
            fixture_row_mut(&mut changed["resolve"]["nodes"], "id", id)["features"] = features;
            assert_eq!(
                inspect_with_lock(&changed, lock)
                    .unwrap()
                    .registry(&manifest),
                Err(RegistryRefusal::Features(name)),
                "invalid features {name}"
            );
        }
        let mut changed = metadata.clone();
        assert!(
            fixture_row_mut(&mut changed["resolve"]["nodes"], "id", id)
                .as_object_mut()
                .unwrap()
                .remove("features")
                .is_some()
        );
        assert_eq!(
            inspect_with_lock(&changed, lock)
                .unwrap()
                .registry(&manifest),
            Err(RegistryRefusal::Features(name))
        );
        let mut renamed_node = metadata.clone();
        fixture_row_mut(&mut renamed_node["resolve"]["nodes"], "id", id)["id"] = json!(name);
        assert_eq!(
            inspect_with_lock(&renamed_node, lock)
                .unwrap()
                .registry(&manifest),
            Err(RegistryRefusal::Features(name)),
            "node must join exact id, not name"
        );
        for collection in ["packages", "nodes"] {
            let mut duplicate_id = metadata.clone();
            let rows = if collection == "packages" {
                &mut duplicate_id["packages"]
            } else {
                &mut duplicate_id["resolve"]["nodes"]
            };
            let mut duplicate = fixture_row_mut(rows, "id", id).clone();
            if collection == "packages" {
                duplicate["name"] = json!("unrelated-id-collision");
            }
            rows.as_array_mut().unwrap().push(duplicate);
            assert_eq!(
                inspect_with_lock(&duplicate_id, lock)
                    .unwrap()
                    .registry(&manifest),
                Err(RegistryRefusal::Metadata),
                "duplicate {collection} id {name}"
            );
        }
    }

    fn assert_registry_helper_edges(
        metadata: &Value,
        lock: &str,
        parent: &'static str,
        parent_id: &str,
        helper: &'static str,
    ) {
        let manifest = registry_manifest(lock);
        for mutation in [
            "missing",
            "duplicate",
            "substituted",
            "renamed",
            "alias",
            "build",
            "dev",
            "target",
            "normal plus extra",
            "duplicate kinds",
            "missing kind",
            "missing target",
        ] {
            let mut changed = metadata.clone();
            let deps =
                &mut fixture_row_mut(&mut changed["resolve"]["nodes"], "id", parent_id)["deps"];
            let original = fixture_row_mut(deps, "name", helper).clone();
            match mutation {
                "missing" => deps
                    .as_array_mut()
                    .unwrap()
                    .retain(|edge| edge["name"] != helper),
                "duplicate" => deps.as_array_mut().unwrap().push(original),
                "alias" => {
                    let mut extra = original;
                    extra["name"] = json!("alias");
                    deps.as_array_mut().unwrap().push(extra);
                }
                _ => {
                    let edge = fixture_row_mut(deps, "name", helper);
                    match mutation {
                        "substituted" => edge["pkg"] = json!("unrelated-id"),
                        "renamed" => edge["name"] = json!("unrelated"),
                        "build" | "dev" => {
                            edge["dep_kinds"] = json!([{"kind":mutation,"target":null}]);
                        }
                        "target" => edge["dep_kinds"] = json!([{"kind":null,"target":"cfg(unix)"}]),
                        "normal plus extra" => {
                            edge["dep_kinds"] =
                                json!([{"kind":null,"target":null},{"kind":"build","target":null}]);
                        }
                        "duplicate kinds" => {
                            edge["dep_kinds"] =
                                json!([{"kind":null,"target":null},{"kind":null,"target":null}]);
                        }
                        "missing kind" => {
                            assert!(
                                edge["dep_kinds"][0]
                                    .as_object_mut()
                                    .unwrap()
                                    .remove("kind")
                                    .is_some()
                            );
                        }
                        _ => {
                            assert!(
                                edge["dep_kinds"][0]
                                    .as_object_mut()
                                    .unwrap()
                                    .remove("target")
                                    .is_some()
                            );
                        }
                    }
                }
            }
            assert_eq!(
                inspect_with_lock(&changed, lock)
                    .unwrap()
                    .registry(&manifest),
                Err(RegistryRefusal::Edge(parent, helper)),
                "{parent}->{helper}: {mutation}"
            );
        }
    }

    #[test]
    fn registry_data_features_and_helper_edges_require_exact_resolution() {
        let (metadata, lock_document) = registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        for (name, id) in [
            ("serde_json", "serde-json-id"),
            ("itoa", "itoa-id"),
            ("zmij", "zmij-id"),
            ("uuid-simd", "uuid-id"),
            ("vsimd", "vsimd-id"),
        ] {
            assert_registry_features(&metadata, &lock, name, id);
        }
        for (parent, parent_id, helper) in [
            ("serde", "fake-serde-id", "serde_core"),
            ("serde_json", "serde-json-id", "serde_core"),
            ("serde_json", "serde-json-id", "itoa"),
            ("serde_json", "serde-json-id", "zmij"),
            ("uuid-simd", "uuid-id", "vsimd"),
        ] {
            assert_registry_helper_edges(&metadata, &lock, parent, parent_id, helper);
        }
    }

    #[test]
    fn registry_data_lock_witness_and_retained_documents_refuse_ambiguity() {
        let (metadata, lock_document) = registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let dependencies = inspect_with_lock(&metadata, &lock).unwrap();
        let manifest = registry_manifest(&lock);
        for mutation in [
            "missing inputs",
            "nonarray inputs",
            "missing",
            "duplicate",
            "wrong id",
            "wrong hash",
            "wrong kind",
            "second lock kind",
            "second lock id",
        ] {
            let mut changed = manifest.clone();
            let witness = changed["identity"]["inputs"][1].clone();
            match mutation {
                "missing inputs" => {
                    assert!(
                        changed["identity"]
                            .as_object_mut()
                            .unwrap()
                            .remove("inputs")
                            .is_some()
                    );
                }
                "nonarray inputs" => changed["identity"]["inputs"] = json!({}),
                "missing" => {
                    assert_eq!(
                        changed["identity"]["inputs"]
                            .as_array_mut()
                            .unwrap()
                            .pop()
                            .unwrap(),
                        witness
                    );
                }
                "duplicate" => changed["identity"]["inputs"]
                    .as_array_mut()
                    .unwrap()
                    .push(witness),
                "wrong id" => changed["identity"]["inputs"][1]["id"] = json!("other.lock"),
                "wrong hash" => {
                    changed["identity"]["inputs"][1]["sha256"] =
                        json!("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
                }
                "wrong kind" => {
                    changed["identity"]["inputs"][1]["kind"] = json!("WorkspaceManifest");
                }
                _ => {
                    let mut extra = witness;
                    if mutation == "second lock kind" {
                        extra["id"] = json!("other.lock");
                    } else {
                        extra["kind"] = json!("WorkspaceManifest");
                    }
                    changed["identity"]["inputs"]
                        .as_array_mut()
                        .unwrap()
                        .push(extra);
                }
            }
            assert_eq!(
                dependencies.registry(&changed),
                Err(RegistryRefusal::Binding),
                "{mutation}"
            );
        }
        for document in [
            json!({}),
            json!({"packages":{},"resolve":{"nodes":[]}}),
            json!({"packages":[],"resolve":{"nodes":{}}}),
        ] {
            let mut malformed = inspect_with_lock(&metadata, &lock).unwrap();
            malformed.metadata = serde_json::to_vec(&document).unwrap();
            assert_eq!(
                malformed.registry(&manifest),
                Err(RegistryRefusal::Metadata)
            );
        }
        let mut malformed = inspect_with_lock(&metadata, &lock).unwrap();
        malformed.lock = toml::to_string(&json!({"package":"not-an-array"})).unwrap();
        assert_eq!(
            malformed.registry(&registry_manifest(&malformed.lock)),
            Err(RegistryRefusal::Lock)
        );
    }

    fn helper_runtime_registry_fixture() -> (Value, Value) {
        let (mut metadata, mut lock) = registry_fixture();
        let packages = json!([
            {"name":"jsonschema","id":"jsonschema-id","version":"0.62.0"},
            {"name":"jsonschema-value","id":"jsonschema-value-id","version":"0.62.0"},
            {"name":"num-traits","id":"num-traits-id","version":"0.2.19"},
            {"name":"outref","id":"outref-id","version":"0.5.2"}
        ]);
        for mut package in packages.as_array().unwrap().iter().cloned() {
            package["source"] = json!("registry+https://github.com/rust-lang/crates.io-index");
            metadata["packages"].as_array_mut().unwrap().push(package);
        }
        let nodes = json!([
            {"id":"outref-id","features":[],"deps":[]},
            {"id":"num-traits-id","features":["std","i128","default"],"deps":[]},
            {"id":"jsonschema-value-id","features":["serde_json","macros","default"],"deps":[
                {"name":"num_traits","pkg":"num-traits-id","dep_kinds":[{"kind":null,"target":null}]},
                {"name":"serde_json","pkg":"serde-json-id","dep_kinds":[{"kind":null,"target":null}]}]},
            {"id":"jsonschema-id","features":["macros"],"deps":[
                {"name":"jsonschema_value","pkg":"jsonschema-value-id","dep_kinds":[{"kind":null,"target":null}]}]}
        ]);
        metadata["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .extend(nodes.as_array().unwrap().iter().cloned());
        fixture_row_mut(&mut metadata["resolve"]["nodes"], "id", "uuid-id")["deps"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name":"outref","pkg":"outref-id","dep_kinds":[{"kind":null,"target":null}]}));
        // Fictional archive checksums: extraction is not frozen-premise validation.
        let locked = json!([
            {"name":"num-traits","version":"0.2.19","checksum":"4444444444444444444444444444444444444444444444444444444444444444"},
            {"name":"outref","version":"0.5.2","checksum":"5555555555555555555555555555555555555555555555555555555555555555"},
            {"name":"jsonschema-value","version":"0.62.0","checksum":"2222222222222222222222222222222222222222222222222222222222222222"},
            {"name":"jsonschema","version":"0.62.0","checksum":"1111111111111111111111111111111111111111111111111111111111111111"},
        ]);
        for mut package in locked.as_array().unwrap().iter().cloned() {
            package["source"] = json!("registry+https://github.com/rust-lang/crates.io-index");
            lock["package"].as_array_mut().unwrap().push(package);
        }
        (metadata, lock)
    }

    fn expected_helper_runtime_packages() -> BTreeMap<String, RegistryPackage> {
        // Independent literal oracle; package keys keep their registry spelling.
        [
            (
                "jsonschema",
                "jsonschema-id",
                "0.62.0",
                "1111111111111111111111111111111111111111111111111111111111111111",
                &["macros"][..],
            ),
            (
                "jsonschema-value",
                "jsonschema-value-id",
                "0.62.0",
                "2222222222222222222222222222222222222222222222222222222222222222",
                &["default", "macros", "serde_json"][..],
            ),
            (
                "num-traits",
                "num-traits-id",
                "0.2.19",
                "4444444444444444444444444444444444444444444444444444444444444444",
                &["default", "i128", "std"][..],
            ),
            (
                "outref",
                "outref-id",
                "0.5.2",
                "5555555555555555555555555555555555555555555555555555555555555555",
                &[][..],
            ),
            (
                "serde_json",
                "serde-json-id",
                "1.0.150",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                &["arbitrary_precision", "std"][..],
            ),
            (
                "uuid-simd",
                "uuid-id",
                "0.8.0",
                "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
                &["default", "detect", "std"][..],
            ),
        ]
        .into_iter()
        .map(|(name, id, version, checksum, features)| {
            (
                name.to_owned(),
                RegistryPackage {
                    package_id: id.to_owned(),
                    version: version.to_owned(),
                    source: "registry+https://github.com/rust-lang/crates.io-index".to_owned(),
                    checksum: checksum.to_owned(),
                    features: features
                        .iter()
                        .map(|feature| (*feature).to_owned())
                        .collect(),
                },
            )
        })
        .collect()
    }

    #[test]
    fn helper_runtime_registry_projects_six_packages_without_widening_scalar_registry() {
        let (mut metadata, mut lock_document) = helper_runtime_registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let dependencies = inspect_with_lock(&metadata, &lock).unwrap();
        let manifest = registry_manifest(&lock);
        let runtime = dependencies.helper_runtime_registry(&manifest).unwrap();
        assert_eq!(
            runtime,
            RegistryProjection {
                packages: expected_helper_runtime_packages(),
                lock_sha256: hex::encode(Sha256::digest(lock.as_bytes())),
            }
        );
        let scalar = dependencies.registry(&manifest).unwrap();
        assert_eq!(scalar.packages, expected_registry_packages());
        assert_eq!(runtime.lock_sha256, scalar.lock_sha256);
        for name in ["serde_json", "uuid-simd"] {
            assert_eq!(runtime.packages.get(name), scalar.packages.get(name));
        }
        // The sidecar does not inherit the scalar/UUID projection's helper prerequisites.
        for (name, id) in [
            ("itoa", "itoa-id"),
            ("zmij", "zmij-id"),
            ("vsimd", "vsimd-id"),
        ] {
            assert!(
                metadata["packages"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["name"] == name)
            );
            assert!(
                lock_document["package"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| row["name"] == name)
            );
            metadata["packages"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["name"] != name);
            metadata["resolve"]["nodes"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["id"] != id);
            lock_document["package"]
                .as_array_mut()
                .unwrap()
                .retain(|row| row["name"] != name);
            for node in metadata["resolve"]["nodes"].as_array_mut().unwrap() {
                node["deps"]
                    .as_array_mut()
                    .unwrap()
                    .retain(|edge| edge["pkg"] != id);
            }
        }
        let reduced_lock = toml::to_string(&lock_document).unwrap();
        let reduced_dependencies = inspect_with_lock(&metadata, &reduced_lock).unwrap();
        assert_eq!(
            reduced_dependencies.helper_runtime_registry(&registry_manifest(&reduced_lock)),
            Ok(RegistryProjection {
                packages: expected_helper_runtime_packages(),
                lock_sha256: hex::encode(Sha256::digest(reduced_lock.as_bytes())),
            })
        );
        assert_eq!(
            reduced_dependencies.registry(&registry_manifest(&reduced_lock)),
            Err(RegistryRefusal::Package("itoa"))
        );
    }

    #[test]
    fn helper_runtime_registry_refuses_missing_duplicate_and_unlocked_packages() {
        let (metadata, lock_document) = helper_runtime_registry_fixture();
        for name in [
            "jsonschema",
            "jsonschema-value",
            "num-traits",
            "outref",
            "serde_json",
            "uuid-simd",
        ] {
            for mutation in [
                "missing package",
                "duplicate package",
                "missing lock",
                "duplicate lock",
                "stale version",
                "nonregistry source",
                "bad checksum",
            ] {
                let mut changed = metadata.clone();
                let mut changed_lock = lock_document.clone();
                let original = fixture_row_mut(&mut changed["packages"], "name", name).clone();
                let locked = fixture_row_mut(&mut changed_lock["package"], "name", name).clone();
                match mutation {
                    "missing package" => changed["packages"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|row| row["name"] != name),
                    "duplicate package" => {
                        let mut extra = original;
                        extra["id"] = json!("second-package-id");
                        changed["packages"].as_array_mut().unwrap().push(extra);
                    }
                    "missing lock" => changed_lock["package"]
                        .as_array_mut()
                        .unwrap()
                        .retain(|row| row["name"] != name),
                    "duplicate lock" => {
                        changed_lock["package"].as_array_mut().unwrap().push(locked);
                    }
                    "stale version" => {
                        fixture_row_mut(&mut changed_lock["package"], "name", name)["version"] =
                            json!("9.8.7");
                    }
                    "nonregistry source" => {
                        fixture_row_mut(&mut changed["packages"], "name", name)["source"] =
                            Value::Null;
                    }
                    _ => {
                        fixture_row_mut(&mut changed_lock["package"], "name", name)["checksum"] =
                            json!("not-sha256");
                    }
                }
                let lock = toml::to_string(&changed_lock).unwrap();
                assert_eq!(
                    inspect_with_lock(&changed, &lock)
                        .unwrap()
                        .helper_runtime_registry(&registry_manifest(&lock)),
                    Err(RegistryRefusal::Package(name)),
                    "{name}: {mutation}"
                );
            }
        }
        // Only Cargo dependency names, never package names or lock keys, are normalized.
        for name in ["jsonschema-value", "num-traits", "uuid-simd"] {
            let mut changed = metadata.clone();
            fixture_row_mut(&mut changed["packages"], "name", name)["name"] =
                json!(name.replace('-', "_"));
            let lock = toml::to_string(&lock_document).unwrap();
            assert_eq!(
                inspect_with_lock(&changed, &lock)
                    .unwrap()
                    .helper_runtime_registry(&registry_manifest(&lock)),
                Err(RegistryRefusal::Package(name)),
                "package spelling {name}"
            );
        }
    }

    #[test]
    fn helper_runtime_registry_captures_features_but_refuses_missing_or_malformed_sets() {
        let (metadata, lock_document) = helper_runtime_registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let manifest = registry_manifest(&lock);
        for (name, id) in [
            ("jsonschema", "jsonschema-id"),
            ("jsonschema-value", "jsonschema-value-id"),
            ("num-traits", "num-traits-id"),
            ("outref", "outref-id"),
            ("serde_json", "serde-json-id"),
            ("uuid-simd", "uuid-id"),
        ] {
            for features in [json!([]), json!(["fictional_feature"])] {
                let mut captured_features = metadata.clone();
                fixture_row_mut(&mut captured_features["resolve"]["nodes"], "id", id)["features"] =
                    features.clone();
                let mut expected = expected_helper_runtime_packages();
                expected.get_mut(name).unwrap().features = if features == json!([]) {
                    BTreeSet::new()
                } else {
                    BTreeSet::from(["fictional_feature".to_owned()])
                };
                assert_eq!(
                    inspect_with_lock(&captured_features, &lock)
                        .unwrap()
                        .helper_runtime_registry(&manifest),
                    Ok(RegistryProjection {
                        packages: expected,
                        lock_sha256: hex::encode(Sha256::digest(lock.as_bytes()))
                    }),
                    "features are DATA, not approval: {name}"
                );
            }
            for features in [
                json!(["std", "std"]),
                json!([""]),
                json!([false]),
                json!([null]),
                json!("std"),
                Value::Null,
            ] {
                let mut malformed_features = metadata.clone();
                fixture_row_mut(&mut malformed_features["resolve"]["nodes"], "id", id)["features"] =
                    features;
                assert_eq!(
                    inspect_with_lock(&malformed_features, &lock)
                        .unwrap()
                        .helper_runtime_registry(&manifest),
                    Err(RegistryRefusal::Features(name)),
                    "malformed features {name}"
                );
            }
            let mut missing_features = metadata.clone();
            assert!(
                fixture_row_mut(&mut missing_features["resolve"]["nodes"], "id", id)
                    .as_object_mut()
                    .unwrap()
                    .remove("features")
                    .is_some()
            );
            assert_eq!(
                inspect_with_lock(&missing_features, &lock)
                    .unwrap()
                    .helper_runtime_registry(&manifest),
                Err(RegistryRefusal::Features(name))
            );
            let mut missing_node = metadata.clone();
            assert!(
                missing_node["resolve"]["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|node| node["id"] == id)
            );
            missing_node["resolve"]["nodes"]
                .as_array_mut()
                .unwrap()
                .retain(|node| node["id"] != id);
            assert_eq!(
                inspect_with_lock(&missing_node, &lock)
                    .unwrap()
                    .helper_runtime_registry(&manifest),
                Err(RegistryRefusal::Features(name))
            );
            assert_helper_runtime_duplicate_ids_refuse(&metadata, &lock, &manifest, name, id);
        }
    }

    fn assert_helper_runtime_duplicate_ids_refuse(
        metadata: &Value,
        lock: &str,
        manifest: &Value,
        name: &str,
        id: &str,
    ) {
        for collection in ["packages", "nodes"] {
            let mut duplicate_ids = metadata.clone();
            let rows = if collection == "packages" {
                &mut duplicate_ids["packages"]
            } else {
                &mut duplicate_ids["resolve"]["nodes"]
            };
            let mut extra = fixture_row_mut(rows, "id", id).clone();
            if collection == "packages" {
                extra["name"] = json!("unrelated-id-collision");
            }
            rows.as_array_mut().unwrap().push(extra);
            assert_eq!(
                inspect_with_lock(&duplicate_ids, lock)
                    .unwrap()
                    .helper_runtime_registry(manifest),
                Err(RegistryRefusal::Metadata),
                "duplicate {collection} ID: {name}"
            );
        }
    }

    fn mutate_helper_runtime_edge(
        deps: &mut Value,
        helper: &str,
        dependency_name: &str,
        mutation: &str,
    ) {
        let original = fixture_row_mut(deps, "name", dependency_name).clone();
        match mutation {
            "missing" => deps
                .as_array_mut()
                .unwrap()
                .retain(|edge| edge["name"] != dependency_name),
            "duplicate" => deps.as_array_mut().unwrap().push(original),
            "alias" => {
                let mut extra = original;
                extra["name"] = json!("alias");
                deps.as_array_mut().unwrap().push(extra);
            }
            _ => {
                let edge = fixture_row_mut(deps, "name", dependency_name);
                match mutation {
                    "substituted ID" => edge["pkg"] = json!(helper),
                    "renamed" => edge["name"] = json!("unrelated"),
                    "hyphenated dependency name" => edge["name"] = json!(helper),
                    "build" | "dev" => {
                        edge["dep_kinds"] = json!([{"kind":mutation,"target":null}]);
                    }
                    "target" => {
                        edge["dep_kinds"] = json!([{"kind":null,"target":"cfg(unix)"}]);
                    }
                    "empty kinds" => edge["dep_kinds"] = json!([]),
                    "duplicate kinds" => {
                        edge["dep_kinds"] =
                            json!([{"kind":null,"target":null},{"kind":null,"target":null}]);
                    }
                    "normal plus build" => {
                        edge["dep_kinds"] =
                            json!([{"kind":null,"target":null},{"kind":"build","target":null}]);
                    }
                    "extra kind field" => edge["dep_kinds"][0]["extra"] = json!(true),
                    field => {
                        assert!(
                            edge["dep_kinds"][0]
                                .as_object_mut()
                                .unwrap()
                                .remove(if field == "missing kind" {
                                    "kind"
                                } else {
                                    "target"
                                })
                                .is_some()
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn helper_runtime_registry_requires_exact_unconditional_normal_edges() {
        let (metadata, lock_document) = helper_runtime_registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let manifest = registry_manifest(&lock);
        for (parent, parent_id, helper, dependency_name) in [
            (
                "jsonschema",
                "jsonschema-id",
                "jsonschema-value",
                "jsonschema_value",
            ),
            (
                "jsonschema-value",
                "jsonschema-value-id",
                "num-traits",
                "num_traits",
            ),
            (
                "jsonschema-value",
                "jsonschema-value-id",
                "serde_json",
                "serde_json",
            ),
            ("uuid-simd", "uuid-id", "outref", "outref"),
        ] {
            for mutation in [
                "missing",
                "duplicate",
                "substituted ID",
                "renamed",
                "alias",
                "build",
                "dev",
                "target",
                "empty kinds",
                "duplicate kinds",
                "normal plus build",
                "missing kind",
                "missing target",
                "extra kind field",
                "hyphenated dependency name",
            ] {
                if mutation == "hyphenated dependency name" && dependency_name == helper {
                    continue;
                }
                let mut changed = metadata.clone();
                let deps =
                    &mut fixture_row_mut(&mut changed["resolve"]["nodes"], "id", parent_id)["deps"];
                mutate_helper_runtime_edge(deps, helper, dependency_name, mutation);
                assert_eq!(
                    inspect_with_lock(&changed, &lock)
                        .unwrap()
                        .helper_runtime_registry(&manifest),
                    Err(RegistryRefusal::Edge(parent, helper)),
                    "{parent}->{helper}: {mutation}"
                );
            }
        }
    }

    #[test]
    fn helper_runtime_registry_joins_opaque_package_ids_not_package_names() {
        let (metadata, lock_document) = helper_runtime_registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let manifest = registry_manifest(&lock);
        for (name, id) in [
            ("jsonschema", "jsonschema-id"),
            ("jsonschema-value", "jsonschema-value-id"),
            ("num-traits", "num-traits-id"),
            ("outref", "outref-id"),
            ("serde_json", "serde-json-id"),
            ("uuid-simd", "uuid-id"),
        ] {
            let mut changed = metadata.clone();
            fixture_row_mut(&mut changed["resolve"]["nodes"], "id", id)["id"] = json!(name);
            assert_eq!(
                inspect_with_lock(&changed, &lock)
                    .unwrap()
                    .helper_runtime_registry(&manifest),
                Err(RegistryRefusal::Features(name)),
                "node lookup must use ID: {name}"
            );
            fixture_row_mut(&mut changed["packages"], "name", name)["id"] = json!(name);
            for node in changed["resolve"]["nodes"].as_array_mut().unwrap() {
                for edge in node["deps"].as_array_mut().unwrap() {
                    if edge["pkg"] == id {
                        edge["pkg"] = json!(name);
                    }
                }
            }
            let mut expected = expected_helper_runtime_packages();
            expected.get_mut(name).unwrap().package_id = name.to_owned();
            assert_eq!(
                inspect_with_lock(&changed, &lock)
                    .unwrap()
                    .helper_runtime_registry(&manifest),
                Ok(RegistryProjection {
                    packages: expected,
                    lock_sha256: hex::encode(Sha256::digest(lock.as_bytes()))
                }),
                "coherent opaque ID change: {name}"
            );
        }
    }

    #[test]
    fn helper_runtime_registry_refuses_stale_lock_witnesses_without_freezing_identity_data() {
        let (metadata, lock_document) = helper_runtime_registry_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let manifest = registry_manifest(&lock);
        for name in [
            "jsonschema",
            "jsonschema-value",
            "num-traits",
            "outref",
            "serde_json",
            "uuid-simd",
        ] {
            for field in ["version", "source", "checksum"] {
                let replacement = match field {
                    "version" => "9.8.7",
                    "source" => "registry+https://example.invalid/fictional-index",
                    _ => "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
                };
                let mut changed = metadata.clone();
                let mut changed_lock = lock_document.clone();
                fixture_row_mut(&mut changed_lock["package"], "name", name)[field] =
                    json!(replacement);
                if field != "checksum" {
                    fixture_row_mut(&mut changed["packages"], "name", name)[field] =
                        json!(replacement);
                }
                let text = toml::to_string(&changed_lock).unwrap();
                let dependencies = inspect_with_lock(&changed, &text).unwrap();
                assert_eq!(
                    dependencies.helper_runtime_registry(&manifest),
                    Err(RegistryRefusal::Binding),
                    "stale witness {name}/{field}"
                );
                let mut expected = expected_helper_runtime_packages();
                let package = expected.get_mut(name).unwrap();
                match field {
                    "version" => package.version = replacement.to_owned(),
                    "source" => package.source = replacement.to_owned(),
                    _ => package.checksum = replacement.to_owned(),
                }
                assert_eq!(
                    dependencies.helper_runtime_registry(&registry_manifest(&text)),
                    Ok(RegistryProjection {
                        packages: expected,
                        lock_sha256: hex::encode(Sha256::digest(text.as_bytes()))
                    }),
                    "coherent DATA change {name}/{field}"
                );
                if field != "checksum" {
                    assert_eq!(
                        inspect_with_lock(&changed, &lock)
                            .unwrap()
                            .helper_runtime_registry(&manifest),
                        Err(RegistryRefusal::Package(name)),
                        "metadata-only {name}/{field}"
                    );
                }
            }
        }
        let dependencies = inspect_with_lock(&metadata, &lock).unwrap();
        let mut duplicate = manifest.clone();
        duplicate["identity"]["inputs"]
            .as_array_mut()
            .unwrap()
            .push(manifest["identity"]["inputs"][1].clone());
        assert_eq!(
            dependencies.helper_runtime_registry(&duplicate),
            Err(RegistryRefusal::Binding)
        );
        let mut missing = manifest.clone();
        assert_eq!(
            missing["identity"]["inputs"]
                .as_array_mut()
                .unwrap()
                .pop()
                .unwrap()["id"],
            "Cargo.lock"
        );
        assert_eq!(
            dependencies.helper_runtime_registry(&missing),
            Err(RegistryRefusal::Binding)
        );
    }

    #[test]
    fn helper_runtime_registry_excludes_unrelated_old_comparator_population() {
        let (mut metadata, mut lock_document) = helper_runtime_registry_fixture();
        let before_lock = toml::to_string(&lock_document).unwrap();
        let before = inspect_with_lock(&metadata, &before_lock)
            .unwrap()
            .helper_runtime_registry(&registry_manifest(&before_lock))
            .unwrap();
        assert_eq!(before.packages, expected_helper_runtime_packages());
        assert!(!before.packages.contains_key("num-cmp"));
        assert!(
            metadata["packages"]
                .as_array()
                .unwrap()
                .iter()
                .all(|row| row["name"] != "num-cmp")
        );
        metadata["packages"].as_array_mut().unwrap().push(json!({
            "name":"num-cmp","id":"unrelated-comparator-id","version":"0.1.0",
            "source":"registry+https://github.com/rust-lang/crates.io-index"
        }));
        metadata["resolve"]["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "id":"unrelated-comparator-id","features":[],"deps":[]
            }));
        lock_document["package"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "name":"num-cmp","version":"0.1.0",
                "source":"registry+https://github.com/rust-lang/crates.io-index",
                "checksum":"3333333333333333333333333333333333333333333333333333333333333333"
            }));
        let lock = toml::to_string(&lock_document).unwrap();
        let projected = inspect_with_lock(&metadata, &lock)
            .unwrap()
            .helper_runtime_registry(&registry_manifest(&lock))
            .unwrap();
        assert_eq!(projected.packages, expected_helper_runtime_packages());
        assert!(!projected.packages.contains_key("num-cmp"));
        assert_eq!(
            projected.lock_sha256,
            hex::encode(Sha256::digest(lock.as_bytes()))
        );
        assert_ne!(projected.lock_sha256, before.lock_sha256);
    }

    fn response_consumer_fixture() -> (Value, Value, Value) {
        let (mut metadata, lock_document) = registry_fixture();
        let owner = json!({"name":"auctioneer-provider", "id":"fictional-provider-id",
            "source":null, "manifest_path":"/fictional/provider/Cargo.toml"});
        metadata["packages"]
            .as_array_mut()
            .unwrap()
            .push(owner.clone());
        metadata["resolve"]["nodes"].as_array_mut().unwrap().push(json!({
            "id":"fictional-provider-id", "features":[], "deps":[
                {"name":"serde", "pkg":"fake-serde-id", "dep_kinds":[{"kind":null,"target":null},{"kind":"build","target":null}]},
                {"name":"serde_json", "pkg":"serde-json-id", "dep_kinds":[{"kind":null,"target":null}]}
            ]
        }));
        (metadata, lock_document, owner)
    }

    #[test]
    fn response_consumer_requires_unique_provider_and_unconditional_normal_selected_edges() {
        let (metadata, lock_document, owner) = response_consumer_fixture();
        let lock = toml::to_string(&lock_document).unwrap();
        let dependencies = inspect_with_lock(&metadata, &lock).unwrap();
        let projection = dependencies.registry(&registry_manifest(&lock)).unwrap();
        assert_eq!(
            dependencies.response_consumer_package(&projection),
            Ok(owner.clone())
        );
        assert_eq!(
            dependencies
                .registry_source_package("serde-json-id")
                .unwrap()["name"],
            "serde_json"
        );
        assert_eq!(
            dependencies.registry_source_package("serde_json"),
            Err(RegistryRefusal::Metadata)
        );
        for helper in ["serde", "serde_json"] {
            for mutation in [
                "missing",
                "duplicate",
                "alias",
                "substituted ID",
                "renamed",
                "build",
                "dev",
                "target",
                "empty kinds",
                "duplicate kinds",
                "missing kind",
                "missing target",
                "extra kind field",
            ] {
                let mut changed = metadata.clone();
                let deps = &mut fixture_row_mut(
                    &mut changed["resolve"]["nodes"],
                    "id",
                    "fictional-provider-id",
                )["deps"];
                mutate_helper_runtime_edge(deps, helper, helper, mutation);
                assert!(
                    inspect_with_lock(&changed, &lock)
                        .unwrap()
                        .response_consumer_package(&projection)
                        .is_err(),
                    "{helper}/{mutation}"
                );
            }
        }
        let mut missing_source = metadata.clone();
        assert!(
            fixture_row_mut(
                &mut missing_source["packages"],
                "id",
                "fictional-provider-id"
            )
            .as_object_mut()
            .unwrap()
            .remove("source")
            .is_some()
        );
        assert_eq!(
            inspect_with_lock(&missing_source, &lock)
                .unwrap()
                .response_consumer_package(&projection),
            Err(RegistryRefusal::Package("auctioneer-provider"))
        );
        for collection in ["packages", "nodes"] {
            for mutation in ["missing", "duplicate"] {
                let mut changed = metadata.clone();
                let rows = if collection == "packages" {
                    &mut changed["packages"]
                } else {
                    &mut changed["resolve"]["nodes"]
                };
                let original = fixture_row_mut(rows, "id", "fictional-provider-id").clone();
                if mutation == "missing" {
                    rows.as_array_mut()
                        .unwrap()
                        .retain(|row| row["id"] != "fictional-provider-id");
                } else {
                    rows.as_array_mut().unwrap().push(original);
                }
                assert!(
                    inspect_with_lock(&changed, &lock)
                        .unwrap()
                        .response_consumer_package(&projection)
                        .is_err(),
                    "{collection}/{mutation}"
                );
            }
        }
    }

    #[test]
    fn actual_metadata_selects_features_and_manifest_parent_together() {
        let dependencies = inspect(&fixture()).unwrap();
        assert_eq!(dependencies.engine_source(), &source_fixture());
        assert_eq!(
            dependencies.syntax_root,
            Path::new("/fake/registry/regex-syntax-0.8.12")
        );
        assert_eq!(dependencies.engine_features.len(), 25_usize);
        assert!(dependencies.engine_features.contains(&"syntax".to_owned()));
    }

    #[test]
    fn wrong_duplicate_and_missing_syntax_packages_refuse_without_filesystem_or_cargo() {
        for index in 0_usize..7_usize {
            let mut value = fixture();
            match index {
                0_usize => {
                    value["packages"].as_array_mut().unwrap().pop().unwrap();
                }
                1_usize => {
                    let duplicate = value["packages"][1_usize].clone();
                    value["packages"].as_array_mut().unwrap().push(duplicate);
                }
                2_usize => value["packages"][1_usize]["version"] = json!("0.8.10"),
                3_usize => value["packages"][1_usize]["source"] = Value::Null,
                4_usize => {
                    value["packages"][1_usize]["manifest_path"] = json!("relative/Cargo.toml");
                }
                5_usize => {
                    value["packages"][1_usize]["manifest_path"] =
                        json!("/fake/../other/Cargo.toml");
                }
                _ => value["packages"][1_usize]["manifest_path"] = json!("/fake/not-a-manifest"),
            }
            assert_eq!(
                inspect(&value).unwrap_err(),
                "metadata does not resolve the engine's locked regex-syntax"
            );
        }
    }

    #[test]
    fn previous_syntax_release_cannot_match_the_current_locked_engine() {
        let mut value = fixture();
        value["packages"][1_usize]["version"] = json!("0.8.11");
        value["packages"][1_usize]["manifest_path"] =
            json!("/fake/registry/regex-syntax-0.8.11/Cargo.toml");
        assert_eq!(
            inspect(&value).unwrap_err(),
            "metadata does not resolve the engine's locked regex-syntax"
        );
    }

    #[test]
    fn missing_duplicate_stale_or_substituted_syntax_lock_entries_refuse() {
        for index in 0_usize..8_usize {
            let mut value = lock_fixture();
            match index {
                0_usize => value["package"] = json!([]),
                1_usize => {
                    let duplicate = value["package"][0_usize].clone();
                    value["package"].as_array_mut().unwrap().push(duplicate);
                }
                2_usize => value["package"][0_usize]["version"] = json!("0.8.11"),
                3_usize => {
                    value["package"][0_usize]["source"] =
                        json!("registry+https://example.invalid/index");
                }
                4_usize => {
                    value["package"][0_usize]["checksum"] =
                        json!("d6f6ff9a378485b298a5286656da665ba74413d36db0979633275d2e708145d4");
                }
                5_usize => {
                    assert!(
                        value["package"][0_usize]
                            .as_object_mut()
                            .unwrap()
                            .remove("checksum")
                            .is_some()
                    );
                }
                6_usize => value["package"][0_usize]["name"] = json!("unrelated"),
                _ => value["package"] = json!({}),
            }
            let lock = toml::to_string(&value).unwrap();
            assert_eq!(
                inspect_with_lock(&fixture(), &lock).unwrap_err(),
                "metadata does not resolve the engine's locked regex-syntax",
                "lock axis {index}"
            );
        }
        for malformed in ["", "[[package", "package = []"] {
            assert_eq!(
                inspect_with_lock(&fixture(), malformed).unwrap_err(),
                "metadata does not resolve the engine's locked regex-syntax"
            );
        }
    }

    #[test]
    fn missing_duplicate_substituted_and_build_only_dependency_edges_refuse() {
        for index in 0_usize..5_usize {
            let mut value = fixture();
            match index {
                0_usize => value["resolve"]["nodes"][0_usize]["deps"] = json!([]),
                1_usize => {
                    let edge = value["resolve"]["nodes"][0_usize]["deps"][0_usize].clone();
                    value["resolve"]["nodes"][0_usize]["deps"]
                        .as_array_mut()
                        .unwrap()
                        .push(edge);
                }
                2_usize => {
                    value["resolve"]["nodes"][0_usize]["deps"][0_usize]["pkg"] = json!("other");
                }
                3_usize => {
                    value["resolve"]["nodes"][0_usize]["deps"][0_usize]["dep_kinds"][0_usize]["kind"] =
                        json!("build");
                }
                _ => {
                    value["resolve"]["nodes"]
                        .as_array_mut()
                        .unwrap()
                        .pop()
                        .unwrap();
                }
            }
            assert_eq!(
                inspect(&value).unwrap_err(),
                "metadata does not resolve the engine's locked regex-syntax"
            );
        }
    }
}
