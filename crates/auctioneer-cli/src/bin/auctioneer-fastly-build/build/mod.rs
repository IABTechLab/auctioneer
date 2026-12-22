//! Execute only the selected locked Cargo guest build, without application boot.
use crate::{Result, artifact, install};
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Output};
use std::{
    env, fs,
    io::{self, Write},
    str,
};

pub(super) fn run() -> Result<()> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .ok_or("missing compiled workspace identity")?
        .canonicalize()
        .map_err(|_error| "invalid compiled workspace identity")?;
    let adapter = workspace.join("crates/auctioneer-adapter-fastly");
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    build(
        &adapter,
        &workspace,
        &mut |arguments, cwd| {
            Command::new(&cargo)
                .args(arguments)
                .current_dir(cwd)
                .output()
        },
        &mut io::stderr(),
    )
}

fn selected_release(text: &str) -> Result<&str> {
    let mut rows = text
        .lines()
        .map(str::split_whitespace)
        .filter(|row| row.clone().next() == Some("rust"));
    let mut row = rows
        .next()
        .ok_or("expected one selected Rust release in .tool-versions")?;
    let _program = row.next();
    let release = row
        .next()
        .ok_or("expected one selected Rust release in .tool-versions")?;
    let parts: Vec<_> = release.split('.').collect();
    if rows.next().is_some()
        || row.next().is_some()
        || parts.len() != 3
        || parts
            .iter()
            .any(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return Err("expected one selected Rust release in .tool-versions");
    }
    Ok(release)
}

fn require_release(output: &[u8], program: &str, release: &str) -> Result<()> {
    let text = str::from_utf8(output).map_err(|_error| "invalid tool version output")?;
    let mut first = text.lines().next().unwrap_or("").split_whitespace();
    if first.next() != Some(program) || first.next() != Some(release) {
        return Err("active Cargo or compiler differs from .tool-versions");
    }
    Ok(())
}

fn cargo(
    arguments: &[&str],
    adapter: &Path,
    invoke: &mut impl FnMut(&[&str], &Path) -> io::Result<Output>,
    diagnostics: &mut impl Write,
) -> Result<Vec<u8>> {
    let output = invoke(arguments, adapter).map_err(|_error| "cannot execute Cargo")?;
    if !output.status.success() {
        for line in output.stdout.split(|byte| *byte == b'\n') {
            let Ok(row) = serde_json::from_slice::<serde_json::Value>(line) else {
                continue;
            };
            if row.get("reason").and_then(Value::as_str) == Some("compiler-message")
                && let Some(rendered) = row
                    .get("message")
                    .and_then(|message| message.get("rendered"))
                    .and_then(Value::as_str)
            {
                diagnostics
                    .write_all(rendered.as_bytes())
                    .map_err(|_error| "cannot write Cargo diagnostics")?;
            }
        }
        diagnostics
            .write_all(&output.stderr)
            .map_err(|_error| "cannot write Cargo diagnostics")?;
        return Err(match arguments.first().copied() {
            Some("--version") => "Cargo command failed: version",
            Some("metadata") => "Cargo command failed: metadata",
            Some("rustc") => "Cargo command failed: rustc",
            Some("build") => "Cargo command failed: build",
            _ => "Cargo command failed",
        });
    }
    Ok(output.stdout)
}

fn build(
    adapter: &Path,
    workspace: &Path,
    invoke: &mut impl FnMut(&[&str], &Path) -> io::Result<Output>,
    diagnostics: &mut impl Write,
) -> Result<()> {
    let tools = fs::read_to_string(workspace.join(".tool-versions"))
        .map_err(|_error| "cannot read selected Rust release")?;
    let release = selected_release(&tools)?;
    require_release(
        &cargo(&["--version"], adapter, invoke, diagnostics)?,
        "cargo",
        release,
    )?;
    let metadata_bytes = cargo(
        &["metadata", "--locked", "--no-deps", "--format-version", "1"],
        adapter,
        invoke,
        diagnostics,
    )?;
    let metadata =
        serde_json::from_slice(&metadata_bytes).map_err(|_error| "invalid Cargo metadata")?;
    let selection = artifact::metadata(&metadata, adapter, workspace)?;
    let arguments = [
        "--locked",
        "--package",
        selection.id.as_str(),
        "--bin",
        "auctioneer-adapter-fastly",
        "--profile",
        "release",
        "--target",
        "wasm32-wasip1",
    ];
    let query: Vec<_> = ["rustc"]
        .into_iter()
        .chain(arguments)
        .chain(["--", "--version", "--verbose"])
        .collect();
    let compiler = cargo(&query, adapter, invoke, diagnostics)?;
    require_release(&compiler, "rustc", release)?;
    let build: Vec<_> = ["build"]
        .into_iter()
        .chain(arguments)
        .chain(["--message-format=json-render-diagnostics"])
        .collect();
    let stdout = cargo(&build, adapter, invoke, diagnostics)?;
    let source = artifact::select(&selection, &stdout, true)?;
    install::copy(&source, &adapter.join("bin/main.wasm"))
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;
    use crate::tests::{Fixture, GUEST};
    use serde_json::json;
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::ExitStatus;

    fn output(stdout: Vec<u8>, success: bool, stderr: &[u8]) -> Output {
        Output {
            status: ExitStatus::from_raw(i32::from(!success) << 8),
            stdout,
            stderr: stderr.to_vec(),
        }
    }
    fn outputs(f: &Fixture) -> Vec<Output> {
        vec![
            output(b"cargo 7.8.9 (fictional)".to_vec(), true, b""),
            output(serde_json::to_vec(&f.metadata).unwrap(), true, b""),
            output(
                b"rustc 7.8.9 (fictional)\nrelease: 7.8.9".to_vec(),
                true,
                b"",
            ),
            output(
                Fixture::messages(&[f.artifact.clone(), f.finished.clone()]),
                true,
                b"",
            ),
        ]
    }

    #[test]
    fn orchestration_binds_exact_package_and_cargo_selected_compiler() {
        let f = Fixture::new();
        let mut pending = outputs(&f).into_iter();
        let mut calls = Vec::new();
        build(
            &f.adapter,
            &f.root,
            &mut |args, cwd| {
                calls.push((
                    args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
                    cwd.to_path_buf(),
                ));
                Ok(pending.next().unwrap())
            },
            &mut Vec::new(),
        )
        .unwrap();
        let expected: Vec<Vec<&str>> = vec![
            vec!["--version"],
            vec!["metadata", "--locked", "--no-deps", "--format-version", "1"],
            vec![
                "rustc",
                "--locked",
                "--package",
                "fictional-package-id",
                "--bin",
                "auctioneer-adapter-fastly",
                "--profile",
                "release",
                "--target",
                "wasm32-wasip1",
                "--",
                "--version",
                "--verbose",
            ],
            vec![
                "build",
                "--locked",
                "--package",
                "fictional-package-id",
                "--bin",
                "auctioneer-adapter-fastly",
                "--profile",
                "release",
                "--target",
                "wasm32-wasip1",
                "--message-format=json-render-diagnostics",
            ],
        ];
        assert_eq!(
            calls.iter().map(|c| c.0.clone()).collect::<Vec<_>>(),
            expected
        );
        assert!(calls.iter().all(|c| c.1 == f.adapter));
        assert_eq!(fs::read(&f.destination).unwrap(), GUEST);
    }

    #[test]
    fn mismatched_cargo_and_compiler_stop_before_build() {
        let f = Fixture::new();
        for index in [0, 2] {
            let mut results = outputs(&f);
            results[index] = output(
                if index == 0 {
                    b"cargo 7.8.8".to_vec()
                } else {
                    b"rustc 7.8.8".to_vec()
                },
                true,
                b"",
            );
            let mut pending = results.into_iter();
            let mut calls = 0;
            f.unchanged(|| {
                build(
                    &f.adapter,
                    &f.root,
                    &mut |_, _| {
                        calls += 1;
                        Ok(pending.next().unwrap())
                    },
                    &mut Vec::new(),
                )
            });
            assert_eq!(calls, index + 1);
        }
    }

    #[test]
    fn failed_query_and_build_emit_only_rendered_diagnostics_and_stderr() {
        let f = Fixture::new();
        for index in [2, 3] {
            let private = "fictional-private-cargo-payload";
            let rows = vec![
                json!({"reason":"compiler-artifact","message":{"rendered":private}}),
                json!({"packages":[{"name":private}],"env":{"FAKE_TOKEN":private}}),
                json!({"reason":"compiler-message","message":{"rendered":"error[E0000]: fictional guest compilation failed\n",
                    "children":[{"message":private}],"private_value":private}}),
                json!({"reason":"compiler-message","message":{"rendered":42_i32,"env":private}}),
                json!({"reason":"compiler-message","message":private}),
                json!([private]),
            ];
            let mut results = outputs(&f);
            results[index] = if index == 2 {
                output(
                    private.as_bytes().to_vec(),
                    false,
                    b"error: fictional compiler target is not installed\n",
                )
            } else {
                let mut stdout = Fixture::messages(&rows);
                stdout.extend_from_slice(b"\nfictional-private-cargo-payload");
                output(stdout, false, b"cargo stderr\n")
            };
            let mut pending = results.into_iter();
            let mut diagnostics = Vec::new();
            let mut count = 0;
            f.unchanged(|| {
                build(
                    &f.adapter,
                    &f.root,
                    &mut |_, _| {
                        count += 1;
                        Ok(pending.next().unwrap())
                    },
                    &mut diagnostics,
                )
            });
            assert_eq!(count, index + 1);
            let diagnostic_text = String::from_utf8(diagnostics).unwrap();
            assert_eq!(
                diagnostic_text,
                if index == 2 {
                    "error: fictional compiler target is not installed\n"
                } else {
                    "error[E0000]: fictional guest compilation failed\ncargo stderr\n"
                }
            );
            assert!(!diagnostic_text.contains(private));
        }
    }

    #[test]
    fn selected_release_and_cargo_compiler_mismatches() {
        assert_eq!(selected_release("rust 7.8.9\nother 1\n").unwrap(), "7.8.9");
        for text in [
            "",
            "rust 7.8.9\nrust 7.8.9\n",
            "rust nightly\n",
            "rust 7.8\n",
            "rust 7.8.9 extra\n",
        ] {
            selected_release(text).unwrap_err();
        }
        for program in ["cargo", "rustc"] {
            require_release(
                format!("{program} 7.8.9 (fictional)\n").as_bytes(),
                program,
                "7.8.9",
            )
            .unwrap();
            for value in [
                format!("{program} 7.8.8"),
                String::new(),
                "foreign 7.8.9".to_owned(),
            ] {
                assert!(require_release(value.as_bytes(), program, "7.8.9").is_err());
            }
        }
    }
    #[test]
    fn cargo_failure_context_identifies_fixed_command_stage() {
        let f = Fixture::new();
        for stage in ["--version", "metadata", "rustc", "build"] {
            let error = cargo(
                &[stage],
                &f.adapter,
                &mut |_, _| Ok(output(Vec::new(), false, b"")),
                &mut Vec::new(),
            )
            .unwrap_err();
            assert_eq!(
                error,
                match stage {
                    "--version" => "Cargo command failed: version",
                    "metadata" => "Cargo command failed: metadata",
                    "rustc" => "Cargo command failed: rustc",
                    "build" => "Cargo command failed: build",
                    _ => panic!("unknown fixture command"),
                }
            );
        }
    }
}
