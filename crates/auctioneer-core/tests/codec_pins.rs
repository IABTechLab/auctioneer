//! The resolved decoder tuple, asserted against `Cargo.lock`.
//!
//! Most decoder crates are not direct auctioneer dependencies — they
//! reach the build through `edgezero-core`, which pins them exactly.
//! This test is therefore the ONLY witness that the decoder auctioneer's
//! memory budget is measured against is the decoder that actually runs:
//! a transitive bump, or a second resolved copy of any of them, would
//! otherwise invalidate the bound silently.
//!
//! It is a pure lockfile parse. It links no codec crate, enables no
//! feature and allocates no decoder, so it stays valid on every target
//! and costs nothing to run.
//!
//! The same parse also anchors the `EdgeZero` revision, because the
//! decoder tuple and the revision that pins it are one fact: a
//! lockfile carrying the tuple at a different revision would prove
//! nothing.
//!
//! Also anchor the JSON and native parser dependencies whose exact versions
//! the SDK's config and ingress allocation audits require.

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs::read_to_string;
    use std::path::PathBuf;

    /// The release identity every SDK package must resolve to, selected by
    /// package name or source provenance so renames cannot evade the check.
    const EDGEZERO_REV: &str = "bdda74c12e2a17390cf5104536a5643d769d6bf9";
    const EDGEZERO_REPOSITORY: &str = "https://github.com/IABTechLab/edgezero";
    const EDGEZERO_TAG: &str = "v1.1.0";

    /// The tuple `Cargo.lock` must resolve. Every exact version here is
    /// upstream's: auctioneer asserts them, it does not declare them.
    /// The separate test-only PNG inflater is not this decoder closure.
    const ASSERTED: &[(&str, &str)] = &[
        ("alloc-no-stdlib", "3.0.0"),
        ("alloc-stdlib", "0.3.0"),
        ("adler2", "2.0.1"),
        ("crc32fast", "1.5.6"),
        ("simd-adler32", "0.3.10"),
        ("async-compression", "0.4.54"),
        ("brotli", "9.1.5"),
        ("brotli-decompressor", "6.4.2"),
        ("compression-codecs", "0.4.49"),
        ("compression-core", "0.4.34"),
        ("flate2", "1.1.11"),
        ("serde_json", "1.0.157"),
        ("hyper", "1.13.1"),
        ("http", "1.6.0"),
        ("bytes", "1.12.2"),
    ];

    fn lockfile_text() -> String {
        let lockfile = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join("Cargo.lock");
        read_to_string(&lockfile)
            .unwrap_or_else(|error| panic!("read {}: {error}", lockfile.display()))
    }

    /// Every `[[package]]` name paired with each version resolved for
    /// it. A name with two versions yields two entries, which is
    /// exactly the second-copy case this test has to catch.
    fn resolved_versions() -> BTreeMap<String, Vec<String>> {
        let text = lockfile_text();
        let mut resolved: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut name: Option<String> = None;
        for line in text.lines() {
            if let Some(value) = line.strip_prefix("name = ") {
                name = Some(value.trim_matches('"').to_owned());
                continue;
            }
            // A `version` key always follows its package's `name` key
            // within the same `[[package]]` block.
            if let Some(value) = line.strip_prefix("version = ")
                && let Some(package) = name.take()
            {
                resolved
                    .entry(package)
                    .or_default()
                    .push(value.trim_matches('"').to_owned());
            }
        }
        resolved
    }

    fn edgezero_source_issue(text: &str) -> Result<(), &'static str> {
        let lock: toml::Value = toml::from_str(text).map_err(|_error| "invalid lock")?;
        let packages = lock
            .get("package")
            .and_then(toml::Value::as_array)
            .ok_or("missing packages")?;
        let expected = format!("git+{EDGEZERO_REPOSITORY}?tag={EDGEZERO_TAG}#{EDGEZERO_REV}");
        let mut seen = BTreeSet::new();
        for package in packages {
            let name = package.get("name").and_then(toml::Value::as_str);
            let source = package.get("source").and_then(toml::Value::as_str);
            let sdk_name = name.is_some_and(|value| value.starts_with("edgezero-"));
            let sdk_source = source.is_some_and(|value| value.contains("/edgezero"));
            if !sdk_name && !sdk_source {
                continue;
            }
            let sdk_package = name.ok_or("missing SDK name")?;
            if !seen.insert(sdk_package) {
                return Err("duplicate SDK package");
            }
            if source != Some(expected.as_str()) {
                return Err("wrong SDK source");
            }
        }
        if seen.is_empty() {
            return Err("missing SDK packages");
        }
        Ok(())
    }

    fn source_fixture() -> serde_json::Value {
        serde_json::json!({
            "package": [
                {
                    "name": "edgezero-core",
                    "version": "0.1.0",
                    "source": "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#bdda74c12e2a17390cf5104536a5643d769d6bf9"
                },
                {
                    "name": "unrelated-package",
                    "version": "1.0.0",
                    "source": "registry+https://github.com/rust-lang/crates.io-index"
                }
            ]
        })
    }

    fn fixture_issue(fixture: &serde_json::Value) -> Result<(), &'static str> {
        let text = toml::to_string(fixture).map_err(|_error| "invalid fixture")?;
        edgezero_source_issue(&text)
    }

    #[test]
    fn codec_pins_match_lockfile() {
        let resolved = resolved_versions();
        for &(crate_name, want) in ASSERTED {
            let versions = resolved.get(crate_name).map_or(&[][..], Vec::as_slice);
            assert_eq!(
                versions.len(),
                1,
                "{crate_name} must resolve to exactly one version, got {versions:?} — \
                 a second copy means the measured decoder is not the one that runs",
            );
            assert_eq!(
                versions.first().map(String::as_str),
                Some(want),
                "{crate_name} drifted from the asserted decoder tuple",
            );
        }
    }

    #[test]
    fn edgezero_sources_all_carry_the_canonical_repository_and_pinned_revision() {
        assert_eq!(edgezero_source_issue(&lockfile_text()), Ok(()));
    }

    #[test]
    fn edgezero_source_oracle_accepts_the_canonical_release() {
        assert_eq!(fixture_issue(&source_fixture()), Ok(()));
    }

    #[test]
    fn edgezero_source_oracle_tracks_renamed_sdk_packages_by_provenance() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["name"] = serde_json::json!("renamed-sdk-package");
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_missing_sdk_population() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        let packages = fixture["package"].as_array_mut().expect("package array");
        assert_eq!(packages[0]["name"], "edgezero-core");
        packages.remove(0);
        assert_eq!(fixture_issue(&fixture), Err("missing SDK packages"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_missing_sdk_name() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        let package = fixture["package"][0].as_object_mut().expect("SDK package");
        assert!(package.contains_key("name"));
        assert!(package.remove("name").is_some());
        assert_eq!(fixture_issue(&fixture), Err("missing SDK name"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_missing_sdk_source() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        let package = fixture["package"][0].as_object_mut().expect("SDK package");
        assert!(package.contains_key("source"));
        assert!(package.remove("source").is_some());
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_the_old_resolved_revision() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#cfcbfd2f41934176bef8f1c48b5a91a927a42e28"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_the_legacy_resolved_revision() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#ea2549fb13728debf5afc34da2e70593061aa05f"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_different_tag() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.0.0#bdda74c12e2a17390cf5104536a5643d769d6bf9"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_the_same_commit_selected_by_revision() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?rev=bdda74c12e2a17390cf5104536a5643d769d6bf9#bdda74c12e2a17390cf5104536a5643d769d6bf9"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_different_resolved_commit() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_duplicate_sdk_names() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        let duplicate = fixture["package"][0].clone();
        fixture["package"]
            .as_array_mut()
            .expect("package array")
            .push(duplicate);
        assert_eq!(fixture_issue(&fixture), Err("duplicate SDK package"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_different_repository_url() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][0]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero.git?tag=v1.1.0#bdda74c12e2a17390cf5104536a5643d769d6bf9"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_mixed_sdk_revisions() {
        let mut fixture = source_fixture();
        fixture["package"].as_array_mut().expect("package array").push(serde_json::json!({
            "name": "edgezero-adapter-axum",
            "version": "0.1.0",
            "source": "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#bdda74c12e2a17390cf5104536a5643d769d6bf9"
        }));
        assert_eq!(fixture_issue(&fixture), Ok(()));
        fixture["package"][2]["source"] = serde_json::json!(
            "git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#0123456789abcdef0123456789abcdef01234567"
        );
        assert_eq!(fixture_issue(&fixture), Err("wrong SDK source"));
    }

    #[test]
    fn flate2_selects_the_audited_rust_inflater() {
        let lock: toml::Value = toml::from_str(&lockfile_text()).expect("valid lock");
        let packages = lock["package"].as_array().expect("packages");
        let flate: Vec<_> = packages
            .iter()
            .filter(|p| p["name"].as_str() == Some("flate2"))
            .collect();
        assert_eq!(flate.len(), 1, "one flate2 source");
        let dependencies = flate[0]["dependencies"].as_array().expect("dependencies");
        let inflater: Vec<_> = dependencies
            .iter()
            .filter_map(toml::Value::as_str)
            .filter(|name| name.split_whitespace().next() == Some("miniz_oxide"))
            .collect();
        // PNG's distinct test-only inflater must not be mistaken for this edge.
        assert_eq!(inflater, ["miniz_oxide 0.9.1"]);
        let selected: Vec<_> = packages
            .iter()
            .filter(|p| {
                p["name"].as_str() == Some("miniz_oxide") && p["version"].as_str() == Some("0.9.1")
            })
            .collect();
        assert_eq!(selected.len(), 1, "one audited inflater source");
    }

    #[test]
    fn edgezero_source_oracle_rejects_invalid_toml() {
        // Deliberately malformed lexical input cannot be serialized as TOML.
        assert_eq!(edgezero_source_issue("[[package"), Err("invalid lock"));
    }

    #[test]
    fn edgezero_source_oracle_rejects_a_missing_package_array() {
        let mut fixture = source_fixture();
        assert_eq!(fixture_issue(&fixture), Ok(()));
        let lock = fixture.as_object_mut().expect("lock object");
        assert!(lock.contains_key("package"));
        assert!(lock.remove("package").is_some());
        assert_eq!(fixture_issue(&fixture), Err("missing packages"));
    }
}
