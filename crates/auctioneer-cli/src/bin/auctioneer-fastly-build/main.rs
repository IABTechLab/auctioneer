//! Native Cargo guest packaging for Fastly's Other frontend.
mod artifact;
mod build;
mod install;

use std::io::{self, Write as _};
use std::process::ExitCode;
use std::result::Result as StdResult;

type Result<T> = StdResult<T, &'static str>;

fn main() -> ExitCode {
    match build::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            let _ignored = writeln!(io::stderr(), "Fastly Cargo packaging refused: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use std::fs;
    use std::path::{Path, PathBuf};
    pub(super) const GUEST: &[u8] = b"\0asm\x01\0\0\0fictional guest";
    pub(super) const OLD: &[u8] = b"existing destination";

    pub(super) struct Fixture {
        pub _owner: tempfile::TempDir,
        pub root: PathBuf,
        pub adapter: PathBuf,
        pub source: PathBuf,
        pub destination: PathBuf,
        pub metadata: Value,
        pub artifact: Value,
        pub finished: Value,
    }

    impl Fixture {
        pub fn new() -> Self {
            let owner = tempfile::tempdir().unwrap();
            let root = owner.path().canonicalize().unwrap();
            let adapter = root.join("crates/auctioneer-adapter-fastly");
            fs::create_dir_all(adapter.join("src")).unwrap();
            fs::write(adapter.join("Cargo.toml"), b"fictional manifest").unwrap();
            fs::write(adapter.join("src/main.rs"), b"").unwrap();
            fs::write(root.join(".tool-versions"), b"rust 7.8.9\n").unwrap();
            let output = root.join("configured-output");
            let source = output.join("wasm32-wasip1/release/auctioneer-adapter-fastly.wasm");
            fs::create_dir_all(source.parent().unwrap()).unwrap();
            fs::write(&source, GUEST).unwrap();
            let destination = adapter.join("bin/main.wasm");
            fs::create_dir_all(destination.parent().unwrap()).unwrap();
            fs::write(&destination, OLD).unwrap();
            let target = json!({"name":"auctioneer-adapter-fastly", "kind":["bin"],
                "crate_types":["bin"], "src_path":adapter.join("src/main.rs")});
            let metadata = json!({"workspace_root":root, "target_directory":output,
                "packages":[{"name":"auctioneer-adapter-fastly", "id":"fictional-package-id",
                    "manifest_path":adapter.join("Cargo.toml"),"targets":[target.clone()]}]});
            let artifact = json!({"reason":"compiler-artifact","package_id":"fictional-package-id",
                "manifest_path":adapter.join("Cargo.toml"),"target":target,
                "profile":{"opt_level":"3","debug_assertions":false,"test":false},
                "fresh":false,"executable":source,"filenames":[source]});
            Self {
                _owner: owner,
                root,
                adapter,
                source,
                destination,
                metadata,
                artifact,
                finished: json!({"reason":"build-finished","success":true}),
            }
        }
        pub fn messages(rows: &[Value]) -> Vec<u8> {
            rows.iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n")
                .into_bytes()
        }
        pub fn unchanged<T>(&self, action: impl FnOnce() -> crate::Result<T>) {
            assert!(
                self.destination.is_file(),
                "before-state destination exists"
            );
            let before = fs::read(&self.destination).unwrap();
            assert!(action().is_err());
            assert_eq!(fs::read(&self.destination).unwrap(), before);
        }
    }

    pub(super) fn mutate(value: &mut Value, pointer: &str, replacement: Value) {
        *value.pointer_mut(pointer).unwrap() = replacement;
    }

    pub(super) fn lexical(parent: &Path, suffix: &str) -> PathBuf {
        PathBuf::from(format!("{}{suffix}", parent.display()))
    }
}
