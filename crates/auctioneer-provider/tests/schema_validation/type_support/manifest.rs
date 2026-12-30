//! Test-only model-input correspondence; no capture or compilation authority.

use crate::schema_build::application::CapturedSeed;
use crate::schema_validation::handoff::SourceInputs;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

// Independent expected paths, not the producer or source-window roster.
const MODEL_PATHS: [&str; 19] = [
    "crates/auctioneer-provider/src/lib.rs",
    "crates/auctioneer-provider/src/types.rs",
    "crates/auctioneer-exchange/src/lib.rs",
    "crates/auctioneer-exchange/src/response.rs",
    "crates/auctioneer-exchange/src/split/mod.rs",
    "crates/auctioneer-openrtb/src/lib.rs",
    "crates/auctioneer-openrtb/src/normalized.rs",
    "crates/auctioneer-openrtb/src/ext/imp.rs",
    "crates/auctioneer-openrtb/src/ext/misc.rs",
    "crates/auctioneer-openrtb/src/ext/mod.rs",
    "crates/auctioneer-openrtb/src/ext/request_prebid.rs",
    "crates/auctioneer-openrtb/src/types/bid_request.rs",
    "crates/auctioneer-openrtb/src/types/device.rs",
    "crates/auctioneer-openrtb/src/types/field.rs",
    "crates/auctioneer-openrtb/src/types/inventory.rs",
    "crates/auctioneer-openrtb/src/types/mod.rs",
    "crates/auctioneer-openrtb/src/types/regs.rs",
    "crates/auctioneer-openrtb/src/types/source.rs",
    "crates/auctioneer-openrtb/src/types/user.rs",
];

const CALLER_SUPPORT_PATHS: [&str; 5] = [
    "crates/auctioneer-exchange/src/privacy_projection.rs",
    "crates/auctioneer-exchange/src/scrub/classified.rs",
    "crates/auctioneer-exchange/src/scrub/fields.rs",
    "crates/auctioneer-exchange/src/scrub/mod.rs",
    "crates/auctioneer-exchange/src/scrub/limits.rs",
];

const MODULE_SEAM_PATHS: [&str; 20] = [
    "crates/auctioneer-exchange/src/run/modules.rs",
    "crates/auctioneer-exchange/src/general/mod.rs",
    "crates/auctioneer-exchange/src/general/execution.rs",
    "crates/auctioneer-exchange/src/general/blocking.rs",
    "crates/auctioneer-exchange/src/general/instances.rs",
    "crates/auctioneer-exchange/src/general/view.rs",
    "crates/auctioneer-exchange/src/general/root.rs",
    "crates/auctioneer-exchange/src/general/impression.rs",
    "crates/auctioneer-exchange/src/general/selection.rs",
    "crates/auctioneer-exchange/src/enrichment/mod.rs",
    "crates/auctioneer-exchange/src/enrichment/execution.rs",
    "crates/auctioneer-exchange/src/enrichment/contextual.rs",
    "crates/auctioneer-exchange/src/module_timing.rs",
    "crates/auctioneer-provider/src/general/mod.rs",
    "crates/auctioneer-provider/src/general_contract.rs",
    "crates/auctioneer-provider/src/general_membership.rs",
    "crates/auctioneer-provider/src/enrichment/mod.rs",
    "crates/auctioneer-provider/src/enrichment_contract.rs",
    "crates/auctioneer-provider/src/module_resources.rs",
    "crates/auctioneer-provider/src/module_applicability.rs",
];

const MODULE_PLAN_PATHS: [&str; 2] = [
    "crates/auctioneer-exchange/src/plan.rs",
    "crates/auctioneer-provider/src/general_plan.rs",
];

fn model_paths() -> impl Iterator<Item = &'static str> {
    MODEL_PATHS
        .into_iter()
        .chain(CALLER_SUPPORT_PATHS)
        .chain(MODULE_SEAM_PATHS)
        .chain(MODULE_PLAN_PATHS)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Refusal {
    Manifest,
    Inputs,
    Source(&'static str),
    Missing(&'static str),
    Duplicate(&'static str),
    Kind(&'static str),
    Digest(&'static str),
    Extra,
}

type Verdict = Result<(), Refusal>;

#[derive(Debug)]
struct Control {
    path: &'static str,
    case: &'static str,
    prepared: bool,
    actual: Verdict,
    expected: Verdict,
}

#[derive(Debug)]
pub(in crate::schema_validation) struct Inspection {
    current: Verdict,
    controls: Result<Vec<Control>, Refusal>,
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn check<'a>(manifest: &Value, source: &impl Fn(&str) -> Option<(&'a [u8], &'a str)>) -> Verdict {
    let rows = manifest
        .pointer("/identity/inputs")
        .and_then(Value::as_array)
        .ok_or(Refusal::Inputs)?;
    for path in model_paths() {
        let mut matching = rows.iter().filter(|row| row["id"].as_str() == Some(path));
        let row = matching.next().ok_or(Refusal::Missing(path))?;
        if matching.next().is_some() {
            return Err(Refusal::Duplicate(path));
        }
        if row["kind"].as_str() != Some("ModelSource") {
            return Err(Refusal::Kind(path));
        }
        let (bytes, checked_sha256) = source(path).ok_or(Refusal::Source(path))?;
        let sha256 = digest(bytes);
        if checked_sha256 != sha256 || row["sha256"].as_str() != Some(sha256.as_str()) {
            return Err(Refusal::Digest(path));
        }
    }
    if rows
        .iter()
        .filter(|row| row["kind"] == "ModelSource")
        .count()
        != model_paths().count()
    {
        return Err(Refusal::Extra);
    }
    Ok(())
}

// Synthetic positive DATA for guard controls only, never the current receipt.
fn fixture_manifest<'a>(
    source: &impl Fn(&str) -> Option<(&'a [u8], &'a str)>,
) -> Result<Value, Refusal> {
    let mut rows = model_paths()
        .map(|path| {
            let (_, sha256) = source(path).ok_or(Refusal::Source(path))?;
            Ok(json!({"id":path,"kind":"ModelSource","sha256":sha256}))
        })
        .collect::<Result<Vec<_>, Refusal>>()?;
    // Existing non-model kinds must remain permitted alongside the exact set.
    rows.push(json!({"id":"Cargo.lock","kind":"Lockfile","sha256":"fixture-lock"}));
    Ok(json!({"identity":{"inputs":rows}}))
}

#[derive(Clone, Copy)]
enum Drift {
    Missing,
    Duplicate,
    Kind,
    Digest,
    WrongPath,
}

fn alter(manifest: &mut Value, index: usize, drift: Drift) -> (&'static str, Refusal) {
    let path = MODEL_PATHS[index];
    let rows = manifest["identity"]["inputs"].as_array_mut().unwrap();
    match drift {
        Drift::Missing => {
            rows.remove(index);
            ("missing", Refusal::Missing(path))
        }
        Drift::Duplicate => {
            let duplicate = rows[index].clone();
            rows.push(duplicate);
            ("duplicate", Refusal::Duplicate(path))
        }
        Drift::Kind => {
            rows[index]["kind"] = json!("GeneratorSource");
            ("kind", Refusal::Kind(path))
        }
        Drift::Digest => {
            rows[index]["sha256"] = json!("0".repeat(64));
            ("digest", Refusal::Digest(path))
        }
        Drift::WrongPath => {
            rows[index]["id"] = json!(format!("./{path}"));
            ("wrong-path", Refusal::Missing(path))
        }
    }
}

fn controls<'a>(
    source: &impl Fn(&str) -> Option<(&'a [u8], &'a str)>,
) -> Result<Vec<Control>, Refusal> {
    let baseline = fixture_manifest(source)?;
    let mut outcomes = Vec::new();
    for (index, path) in MODEL_PATHS.into_iter().enumerate() {
        let row = &baseline["identity"]["inputs"][index];
        let present = row["id"] == path && row["kind"] == "ModelSource";
        outcomes.push(Control {
            path,
            case: "before",
            prepared: present,
            actual: check(&baseline, source),
            expected: Ok(()),
        });
        for drift in [
            Drift::Missing,
            Drift::Duplicate,
            Drift::Kind,
            Drift::Digest,
            Drift::WrongPath,
        ] {
            let mut changed = baseline.clone();
            let (case, refusal) = alter(&mut changed, index, drift);
            outcomes.push(Control {
                path,
                case,
                prepared: present && changed != baseline,
                actual: check(&changed, source),
                expected: Err(refusal),
            });
        }
        outcomes.push(Control {
            path,
            case: "restored",
            prepared: present,
            actual: check(&baseline, source),
            expected: Ok(()),
        });
    }
    let mut extra = baseline.clone();
    let extra_path = "crates/auctioneer-openrtb/src/types/bid_response.rs";
    extra["identity"]["inputs"]
        .as_array_mut()
        .unwrap()
        .push(json!({
            "id":extra_path,"kind":"ModelSource","sha256":digest(b"extra model fixture")
        }));
    outcomes.push(Control {
        path: extra_path,
        case: "extra",
        prepared: !MODEL_PATHS.contains(&extra_path) && extra != baseline,
        actual: check(&extra, source),
        expected: Err(Refusal::Extra),
    });
    Ok(outcomes)
}

// Borrow only the already checked window; return owned outcomes for retention.
pub(in crate::schema_validation) fn inspect(
    inputs: &SourceInputs<'_>,
    seed: &CapturedSeed,
) -> Inspection {
    let source = |path: &str| {
        inputs
            .source_record(path)
            .map(|(_, bytes, sha256)| (bytes, sha256))
    };
    let current = serde_json::from_slice::<Value>(&seed.manifest_bytes)
        .map_err(|_error| Refusal::Manifest)
        .and_then(|manifest| check(&manifest, &source));
    Inspection {
        current,
        controls: controls(&source),
    }
}

pub(super) fn corresponds(result: &Inspection) -> bool {
    result.current == Ok(())
        && result.controls.as_ref().is_ok_and(|outcomes| {
            outcomes.len() == 134
                && outcomes
                    .iter()
                    .all(|row| row.prepared && row.actual == row.expected)
        })
}

pub(in crate::schema_validation) fn assert_controls_retained(result: &Inspection) {
    let failures = result.controls.as_ref().map(|outcomes| {
        outcomes
            .iter()
            .filter(|row| !row.prepared || row.actual != row.expected)
            .map(|row| (row.path, row.case, row.prepared, row.actual, row.expected))
            .collect::<Vec<_>>()
    });
    // Nineteen before/five-drift/restored groups, plus the extra-path control.
    let complete = result
        .controls
        .as_ref()
        .is_ok_and(|outcomes| outcomes.len() == 134);
    assert!(
        complete && failures.as_ref().is_ok_and(Vec::is_empty) && result.current == Ok(()),
        "model manifest correspondence: current={:?}; controls={failures:?}",
        result.current
    );
}

#[cfg(test)]
mod tests {
    use super::{
        CALLER_SUPPORT_PATHS, Drift, Inspection, MODEL_PATHS, MODULE_PLAN_PATHS, MODULE_SEAM_PATHS,
        Refusal, assert_controls_retained, check, controls, digest, fixture_manifest,
    };
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn caller_support_manifest_requires_five_exact_source_records() {
        let paths = [
            "crates/auctioneer-exchange/src/privacy_projection.rs",
            "crates/auctioneer-exchange/src/scrub/classified.rs",
            "crates/auctioneer-exchange/src/scrub/fields.rs",
            "crates/auctioneer-exchange/src/scrub/mod.rs",
            "crates/auctioneer-exchange/src/scrub/limits.rs",
        ];
        let records = MODEL_PATHS
            .iter()
            .chain(&paths)
            .chain(&CALLER_SUPPORT_PATHS)
            .chain(&MODULE_SEAM_PATHS)
            .chain(&MODULE_PLAN_PATHS)
            .map(|path| (*path, digest(path.as_bytes())))
            .collect::<BTreeMap<_, _>>();
        let source = |path: &str| {
            records
                .get_key_value(path)
                .map(|(original, sha256)| (original.as_bytes(), sha256.as_str()))
        };
        let baseline = fixture_manifest(&source).unwrap();
        let (mut outcomes, mut bindings) = (0_usize, 0_usize);
        for path in paths {
            let expected_sha256 = records[path].as_str();
            let index = baseline["identity"]["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .position(|row| row["id"] == path)
                .unwrap();
            assert_eq!(
                baseline["identity"]["inputs"][index],
                json!({"id": path, "kind": "ModelSource", "sha256": expected_sha256})
            );
            assert_eq!(check(&baseline, &source), Ok(()));
            outcomes += 1;
            for (drift, refusal) in [
                (Drift::Missing, Refusal::Missing(path)),
                (Drift::Duplicate, Refusal::Duplicate(path)),
                (Drift::Kind, Refusal::Kind(path)),
                (Drift::Digest, Refusal::Digest(path)),
                (Drift::WrongPath, Refusal::Missing(path)),
            ] {
                let mut changed = baseline.clone();
                let rows = changed["identity"]["inputs"].as_array_mut().unwrap();
                match drift {
                    Drift::Missing => {
                        rows.remove(index);
                    }
                    Drift::Duplicate => {
                        let duplicate = rows[index].clone();
                        rows.push(duplicate);
                    }
                    Drift::Kind => {
                        rows[index]["kind"] = json!("GeneratorSource");
                    }
                    Drift::Digest => {
                        rows[index]["sha256"] = json!("0".repeat(64));
                    }
                    Drift::WrongPath => {
                        rows[index]["id"] = json!(format!("./{path}"));
                    }
                }
                assert_ne!(changed, baseline);
                assert_eq!(check(&changed, &source), Err(refusal));
                outcomes += 1;
            }
            assert_eq!(check(&baseline, &source), Ok(()));
            outcomes += 1;
            bindings += 1;
        }
        assert_eq!(outcomes, 35);
        assert_eq!(bindings, 5);
    }

    #[test]
    fn model_manifest_requires_exact_paths_kind_and_checked_source_digests() {
        let bytes = b"model-source guard fixture".as_slice();
        let sha256 = digest(bytes);
        let source = |path: &str| {
            (MODEL_PATHS.contains(&path)
                || CALLER_SUPPORT_PATHS.contains(&path)
                || MODULE_SEAM_PATHS.contains(&path)
                || MODULE_PLAN_PATHS.contains(&path))
            .then_some((bytes, sha256.as_str()))
        };
        let manifest = fixture_manifest(&source).unwrap();
        assert_controls_retained(&Inspection {
            current: check(&manifest, &source),
            controls: controls(&source),
        });
    }
}
