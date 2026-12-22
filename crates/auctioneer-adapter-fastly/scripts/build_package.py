#!/usr/bin/env python3
"""Build the selected Cargo guest for Fastly's Other frontend (Python 3 only)."""

import contextlib
import json
import io
import os
from pathlib import Path
import re
import secrets
import shutil
import stat
import subprocess
import sys
import unittest
import tempfile
from unittest.mock import patch

PACKAGE = "auctioneer-adapter-fastly"
TARGET = "wasm32-wasip1"
WASM_HEADER = b"\0asm\x01\0\0\0"


class Refusal(Exception):
    """The build cannot safely identify or install the selected guest."""


def absolute_path(value):
    """Accept normal absolute spellings, without traversal or lexical aliases."""
    if not isinstance(value, str) or not value.startswith("/"):
        raise Refusal("expected an absolute Cargo path")
    if any(part in (".", "..", "") for part in value.split("/")[1:]):
        raise Refusal("unsafe Cargo path")
    return Path(value)


def canonical_file(value, expected):
    path = absolute_path(value)
    if path != expected or path.resolve(strict=True) != path or not path.is_file():
        raise Refusal("Cargo source identity differs")
    return path


def select_metadata(metadata, adapter, workspace):
    """Bind Cargo's exact package/bin and effective output directory."""
    if absolute_path(metadata.get("workspace_root")) != workspace:
        raise Refusal("Cargo workspace identity differs")
    packages = [row for row in metadata.get("packages", [])
                if row.get("name") == PACKAGE]
    if len(packages) != 1:
        raise Refusal("expected exactly one adapter package")
    package = packages[0]
    manifest = canonical_file(package.get("manifest_path"), adapter / "Cargo.toml")
    package_id = package.get("id")
    if not isinstance(package_id, str) or not package_id:
        raise Refusal("missing Cargo package identity")
    targets = [row for row in package.get("targets", []) if row.get("name") == PACKAGE]
    if len(targets) != 1:
        raise Refusal("expected exactly one adapter binary")
    target = targets[0]
    if target.get("kind") != ["bin"] or target.get("crate_types") != ["bin"]:
        raise Refusal("adapter target is not a binary")
    source = canonical_file(target.get("src_path"), adapter / "src/main.rs")
    target_dir = absolute_path(metadata.get("target_directory"))
    if target_dir.resolve() != target_dir:
        raise Refusal("Cargo target directory has symlinked ancestors")
    return {"id": package_id, "manifest": str(manifest), "source": str(source), "target_dir": target_dir}


def select_artifact(selection, stdout, returncode):
    """Select only a successful invocation's single current guest artifact."""
    if returncode != 0:
        raise Refusal("Cargo build failed")
    try:
        rows = [json.loads(line) for line in stdout.splitlines() if line.strip()]
    except (TypeError, ValueError) as error:
        raise Refusal("invalid Cargo build messages") from error
    if not rows or any(not isinstance(row, dict) for row in rows):
        raise Refusal("invalid Cargo build messages")
    finished = [row for row in rows if row.get("reason") == "build-finished"]
    if (len(finished) != 1 or rows[-1] is not finished[0]
            or finished[0].get("success") is not True):
        raise Refusal("missing final successful Cargo build record")
    candidates = []
    expected = selection["target_dir"] / TARGET / "release" / (PACKAGE + ".wasm")
    for row in rows:
        target = row.get("target") or {}
        if (row.get("reason") != "compiler-artifact"
                or row.get("package_id") != selection["id"]
                or target.get("name") != PACKAGE):
            continue
        profile = row.get("profile") or {}
        if (row.get("manifest_path") != selection["manifest"]
                or target.get("kind") != ["bin"] or target.get("crate_types") != ["bin"]
                or target.get("src_path") != selection["source"]
                or profile.get("opt_level") != "3"
                or profile.get("debug_assertions") is not False
                or profile.get("test") is not False
                or type(row.get("fresh")) is not bool):
            raise Refusal("Cargo artifact identity or release profile differs")
        executable = absolute_path(row.get("executable"))
        if executable != expected or row.get("filenames") != [str(executable)]:
            raise Refusal("Cargo artifact is not the selected guest output")
        candidates.append(executable)
    if len(candidates) != 1:
        raise Refusal("expected exactly one current guest binary")
    return candidates[0]


@contextlib.contextmanager
def directory_chain(path, create_leaf=False):
    """Pin every directory without following links; recheck before replacement."""
    path = absolute_path(str(path))
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    with contextlib.ExitStack() as owned:
        current = os.open("/", flags)
        owned.callback(os.close, current)
        links = []
        for index, part in enumerate(path.parts[1:]):
            if create_leaf and index == len(path.parts) - 2:
                try:
                    os.mkdir(part, dir_fd=current)
                except FileExistsError:
                    pass
            child = os.open(part, flags, dir_fd=current)
            owned.callback(os.close, child)
            links.append((current, part, os.fstat(child)))
            current = child

        def verify():
            for parent, name, original in links:
                now = os.stat(name, dir_fd=parent, follow_symlinks=False)
                if not stat.S_ISDIR(now.st_mode) or not os.path.samestat(original, now):
                    raise Refusal("output directory changed")
        verify()
        yield current, verify


def file_state(info):
    return (info.st_dev, info.st_ino, info.st_mode, info.st_size,
            info.st_mtime_ns, info.st_ctime_ns)


def destination_state(parent, name):
    try:
        info = os.stat(name, dir_fd=parent, follow_symlinks=False)
    except FileNotFoundError:
        return None
    if not stat.S_ISREG(info.st_mode):
        raise Refusal("destination is not a regular file")
    return file_state(info)


def safe_copy(source, destination):
    """Atomically install regular WASM; every refusal leaves old bytes intact."""
    source = absolute_path(str(source))
    destination = absolute_path(str(destination))
    with directory_chain(source.parent) as (source_dir, verify_source):
        descriptor = os.open(source.name, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK,
                             dir_fd=source_dir)
        with os.fdopen(descriptor, "rb") as reader:
            original = os.fstat(reader.fileno())
            if not stat.S_ISREG(original.st_mode) or reader.read(8) != WASM_HEADER:
                raise Refusal("selected artifact is not regular WASM")
            reader.seek(0)
            with directory_chain(destination.parent, create_leaf=True) as (output_dir, verify_output):
                before = destination_state(output_dir, destination.name)
                if before is not None and before[:2] == file_state(original)[:2]:
                    raise Refusal("source and destination are the same file")
                temporary = ".main.wasm-" + secrets.token_hex(16)
                descriptor = os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL
                                     | os.O_NOFOLLOW, 0o600, dir_fd=output_dir)
                try:
                    with os.fdopen(descriptor, "wb") as writer:
                        shutil.copyfileobj(reader, writer)
                        writer.flush()
                        os.fsync(writer.fileno())
                    verify_source()
                    verify_output()
                    named_source = os.stat(source.name, dir_fd=source_dir, follow_symlinks=False)
                    if (file_state(os.fstat(reader.fileno())) != file_state(original)
                            or file_state(named_source) != file_state(original)
                            or destination_state(output_dir, destination.name) != before):
                        raise Refusal("artifact or destination changed during copy")
                    os.replace(temporary, destination.name, src_dir_fd=output_dir,
                               dst_dir_fd=output_dir)
                finally:
                    try:
                        os.unlink(temporary, dir_fd=output_dir)
                    except FileNotFoundError:
                        pass


def selected_release(tool_file):
    rows = [line.split() for line in tool_file.read_text().splitlines()
            if line.split() and line.split()[0] == "rust"]
    if len(rows) != 1 or len(rows[0]) != 2 or not re.fullmatch(r"\d+\.\d+\.\d+", rows[0][1]):
        raise Refusal("expected one selected Rust release in .tool-versions")
    return rows[0][1]


def require_release(output, program, release):
    first = output.splitlines()[0].split() if output.splitlines() else []
    if len(first) < 2 or first[:2] != [program, release]:
        raise Refusal("active " + program + " differs from .tool-versions")


def cargo(arguments, adapter):
    result = subprocess.run(["cargo", *arguments], cwd=adapter, capture_output=True, text=True)
    if result.returncode != 0:
        # Cargo's structured stdout also contains artifacts and metadata: emit
        # only the rendered compiler diagnostics, never arbitrary JSON payloads.
        for line in result.stdout.splitlines():
            try:
                message = json.loads(line)
            except ValueError:
                continue
            if not isinstance(message, dict) or message.get("reason") != "compiler-message":
                continue
            diagnostic = message.get("message")
            if isinstance(diagnostic, dict) and isinstance(diagnostic.get("rendered"), str):
                sys.stderr.write(diagnostic["rendered"])
        sys.stderr.write(result.stderr)
        raise Refusal("Cargo command failed: " + arguments[0])
    return result.stdout


def build(adapter):
    workspace = adapter.parents[1]
    release = selected_release(workspace / ".tool-versions")
    require_release(cargo(["--version"], adapter), "cargo", release)
    metadata = json.loads(cargo(["metadata", "--locked", "--no-deps", "--format-version", "1"], adapter))
    selection = select_metadata(metadata, adapter, workspace)
    arguments = ["--locked", "--package", selection["id"], "--bin", PACKAGE,
                 "--profile", "release", "--target", TARGET]
    # Ask Cargo's selected compiler, including build.rustc and both wrappers.
    # The final target's version-only query emits no guest; dependencies may be cached/built.
    compiler = cargo(["rustc", *arguments, "--", "--version", "--verbose"], adapter)
    require_release(compiler, "rustc", release)
    stdout = cargo(["build", *arguments, "--message-format=json-render-diagnostics"], adapter)
    artifact = select_artifact(selection, stdout, 0)
    safe_copy(artifact, adapter / "bin/main.wasm")


class BuildPackageTests(unittest.TestCase):
    def setUp(self):
        self.owner = tempfile.TemporaryDirectory()
        self.addCleanup(self.owner.cleanup)
        self.root = Path(self.owner.name).resolve()
        self.package = "auctioneer-adapter-fastly"
        self.target = "wasm32-wasip1"
        self.adapter = self.root / "crates" / self.package
        (self.adapter / "src").mkdir(parents=True)
        (self.adapter / "Cargo.toml").write_bytes(b"fictional manifest")
        (self.adapter / "src/main.rs").write_bytes(b"")
        self.output = self.root / "configured-output"
        self.source = self.output / self.target / "release" / (self.package + ".wasm")
        self.source.parent.mkdir(parents=True)
        self.source.write_bytes(b"\0asm\x01\0\0\0fictional guest")
        self.destination = self.adapter / "bin/main.wasm"
        self.destination.parent.mkdir()
        self.destination.write_bytes(b"existing destination")
        self.metadata = {"workspace_root": str(self.root), "target_directory": str(self.output),
                         "packages": [{"name": self.package, "id": "fictional-package-id",
                                       "manifest_path": str(self.adapter / "Cargo.toml"),
                                       "targets": [{"name": self.package, "kind": ["bin"], "crate_types": ["bin"],
                                                    "src_path": str(self.adapter / "src/main.rs")}]}]}
        self.selection = select_metadata(self.metadata, self.adapter, self.root)
        self.artifact = {"reason": "compiler-artifact", "package_id": "fictional-package-id",
                         "manifest_path": str(self.adapter / "Cargo.toml"),
                         "target": self.metadata["packages"][0]["targets"][0].copy(),
                         "profile": {"opt_level": "3", "debug_assertions": False, "test": False},
                         "fresh": False, "executable": str(self.source), "filenames": [str(self.source)]}
        self.finished = {"reason": "build-finished", "success": True}

    def messages(self, rows=None):
        return "\n".join(json.dumps(row) for row in (rows if rows is not None else [self.artifact, self.finished]))

    def unchanged_refusal(self, operation):
        self.assertTrue(self.destination.is_file())
        before = self.destination.read_bytes()
        with self.assertRaises((Refusal, OSError, ValueError)):
            operation()
        self.assertEqual(self.destination.read_bytes(), before)

    def test_fresh_and_incremental_current_output_honors_target_directory(self):
        for fresh in (False, True):
            with self.subTest(fresh=fresh):
                self.artifact["fresh"] = fresh
                selected = select_artifact(self.selection, self.messages(), 0)
                self.assertEqual(selected, self.source)
                safe_copy(selected, self.destination)
                self.assertEqual(self.destination.read_bytes(), b"\0asm\x01\0\0\0fictional guest")

    def test_metadata_identity_properties_refuse_independently(self):
        changes = [("workspace_root", str(self.root / "other")), ("target_directory", "../target"),
                   ("packages.0.name", "foreign"), ("packages.0.id", ""),
                   ("packages.0.manifest_path", str(self.root / "Cargo.toml")),
                   ("packages.0.targets.0.name", "foreign"), ("packages.0.targets.0.kind", ["lib"]),
                   ("packages.0.targets.0.crate_types", ["cdylib"]),
                   ("packages.0.targets.0.src_path", str(self.adapter / "src/foreign.rs"))]
        for dotted, value in changes:
            with self.subTest(property=dotted):
                changed = json.loads(json.dumps(self.metadata))
                node = changed
                parts = dotted.split(".")
                for part in parts[:-1]:
                    node = node[int(part)] if isinstance(node, list) else node[part]
                node[parts[-1]] = value
                self.unchanged_refusal(lambda: select_metadata(changed, self.adapter, self.root))
        for key in ("packages", "targets"):
            changed = json.loads(json.dumps(self.metadata))
            rows = changed[key] if key == "packages" else changed["packages"][0][key]
            rows.append(rows[0].copy())
            self.unchanged_refusal(lambda: select_metadata(changed, self.adapter, self.root))

    def test_artifact_identity_properties_refuse_independently(self):
        changes = [("package_id", "foreign"), ("manifest_path", str(self.root / "Cargo.toml")),
                   ("target.name", "foreign"), ("target.kind", ["lib"]),
                   ("target.crate_types", ["cdylib"]), ("target.src_path", str(self.root / "other.rs")),
                   ("profile.opt_level", "0"), ("profile.debug_assertions", True), ("profile.test", True),
                   ("fresh", None), ("executable", None), ("filenames", []),
                   ("executable", str(self.output / "release" / (self.package + ".wasm"))),
                   ("executable", str(self.root / self.target / "release" / (self.package + ".wasm"))),
                   ("executable", str(self.output / self.target / "debug" / (self.package + ".wasm"))),
                   ("executable", str(self.source.parent) + "/../release/" + self.source.name)]
        for dotted, value in changes:
            with self.subTest(property=dotted, value=value):
                changed = json.loads(json.dumps(self.artifact))
                parts = dotted.split(".")
                node = changed if len(parts) == 1 else changed[parts[0]]
                node[parts[-1]] = value
                self.unchanged_refusal(lambda: select_artifact(self.selection, self.messages([changed, self.finished]), 0))

    def test_process_and_final_record_properties_refuse_independently(self):
        self.unchanged_refusal(lambda: select_artifact(self.selection, self.messages(), 1))
        for rows in ([self.artifact], [self.artifact, {"reason": "build-finished", "success": False}],
                     [self.artifact, self.finished, self.finished], [self.finished, self.artifact],
                     [self.artifact, self.finished, {"reason": "future-incompat-report"}],
                     [self.artifact, self.artifact, self.finished], [self.finished]):
            with self.subTest(rows=rows):
                self.unchanged_refusal(lambda: select_artifact(self.selection, self.messages(rows), 0))
        self.unchanged_refusal(lambda: select_artifact(self.selection, "not JSON", 0))
        self.assertTrue(self.source.is_file(), "stale conventional output exists")
        self.unchanged_refusal(lambda: select_artifact(self.selection, self.messages([self.finished]), 0))

    def test_safe_copy_refuses_non_wasm_and_traversal(self):
        self.source.write_bytes(b"not wasm")
        self.unchanged_refusal(lambda: safe_copy(self.source, self.destination))
        self.source.write_bytes(b"\0asm\x01\0\0\0guest")
        for source, destination in ((str(self.source.parent) + "/../release/" + self.source.name, self.destination),
                                    (self.source, str(self.destination.parent) + "/../bin/main.wasm")):
            self.unchanged_refusal(lambda: safe_copy(source, destination))
        self.source.unlink()
        self.source.mkdir()
        self.unchanged_refusal(lambda: safe_copy(self.source, self.destination))

    @unittest.skipUnless(hasattr(os, "symlink"), "requires filesystem symlinks")
    def test_source_destination_and_ancestor_symlinks_refuse(self):
        original = self.source.with_name("original.wasm")
        self.source.rename(original)
        self.source.symlink_to(original)
        self.unchanged_refusal(lambda: safe_copy(self.source, self.destination))
        self.source.unlink(); original.rename(self.source)
        for parent, selected in ((self.source.parent, "source"), (self.destination.parent, "destination")):
            renamed = parent.with_name(parent.name + "-original")
            parent.rename(renamed); parent.symlink_to(renamed, target_is_directory=True)
            self.unchanged_refusal(lambda: safe_copy(self.source, self.destination))
            parent.unlink(); renamed.rename(parent)
        original = self.destination.with_name("original.wasm")
        self.destination.rename(original); self.destination.symlink_to(original)
        self.unchanged_refusal(lambda: safe_copy(self.source, self.destination))
        self.assertTrue(self.destination.is_symlink())
        self.assertEqual(original.read_bytes(), b"existing destination")

    def test_metadata_source_manifest_and_target_directory_symlinks_refuse(self):
        for path in (self.adapter / "Cargo.toml", self.adapter / "src/main.rs", self.output):
            with self.subTest(path=path):
                original = path.with_name(path.name + "-original")
                path.rename(original)
                path.symlink_to(original, target_is_directory=original.is_dir())
                self.unchanged_refusal(lambda: select_metadata(self.metadata, self.adapter, self.root))
                path.unlink()
                original.rename(path)

    def test_regular_cargo_two_link_promotion_is_valid(self):
        os.link(self.source, self.source.with_name("promotion-alias.wasm"))
        self.assertEqual(self.source.stat().st_nlink, 2)
        safe_copy(self.source, self.destination)
        self.assertEqual(self.destination.read_bytes(), b"\0asm\x01\0\0\0fictional guest")

    def test_orchestration_binds_exact_package_and_cargo_selected_compiler(self):
        (self.root / ".tool-versions").write_text("rust 7.8.9\n")
        arguments = ["--locked", "--package", "fictional-package-id", "--bin",
                     "auctioneer-adapter-fastly", "--profile", "release", "--target", "wasm32-wasip1"]
        outputs = ["cargo 7.8.9 (fictional)", json.dumps(self.metadata),
                   "rustc 7.8.9 (fictional)\nrelease: 7.8.9", self.messages()]
        results = [subprocess.CompletedProcess([], 0, output, "") for output in outputs]
        with patch(__name__ + ".subprocess.run", side_effect=results) as calls:
            build(self.adapter)
        expected = [["cargo", "--version"],
                    ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
                    ["cargo", "rustc", *arguments, "--", "--version", "--verbose"],
                    ["cargo", "build", *arguments, "--message-format=json-render-diagnostics"]]
        self.assertEqual([call.args[0] for call in calls.call_args_list], expected)
        self.assertTrue(all(call.kwargs["cwd"] == self.adapter for call in calls.call_args_list))
        self.assertEqual(self.destination.read_bytes(), b"\0asm\x01\0\0\0fictional guest")
        for index in (0, 2):
            changed = outputs[:]
            changed[index] = ("cargo" if index == 0 else "rustc") + " 7.8.8 (fictional)"
            results = [subprocess.CompletedProcess([], 0, output, "") for output in changed]
            with patch(__name__ + ".subprocess.run", side_effect=results) as calls:
                self.unchanged_refusal(lambda: build(self.adapter))
                self.assertEqual(calls.call_count, index + 1)
        private_value = "fictional-private-cargo-payload"
        with self.subTest(failure="query-stderr"):
            results = [subprocess.CompletedProcess([], 0, output, "") for output in outputs[:3]]
            results[2] = subprocess.CompletedProcess(
                [], 1, private_value,
                "error: fictional compiler target is not installed\n")
            diagnostics = io.StringIO()
            self.assertTrue(self.destination.is_file())
            before = self.destination.read_bytes()
            with patch(__name__ + ".subprocess.run", side_effect=results) as calls, contextlib.redirect_stderr(diagnostics):
                with self.assertRaisesRegex(Refusal, "^Cargo command failed: rustc$"):
                    build(self.adapter)
            self.assertEqual(calls.call_count, 3)
            self.assertEqual(self.destination.read_bytes(), before)
            self.assertEqual(diagnostics.getvalue(),
                             "error: fictional compiler target is not installed\n")
            self.assertNotIn(private_value, diagnostics.getvalue())
        with self.subTest(failure="build-rendered-json"):
            results = [subprocess.CompletedProcess([], 0, output, "") for output in outputs]
            failure_rows = [
                {"reason": "compiler-artifact", "message": {"rendered": private_value}},
                {"packages": [{"name": private_value}], "env": {"FAKE_TOKEN": private_value}},
                {"reason": "compiler-message", "message": {
                    "rendered": "error[E0000]: fictional guest compilation failed\n",
                    "children": [{"message": private_value}], "private_value": private_value}},
                {"reason": "compiler-message", "message": {"rendered": 42, "env": private_value}},
                {"reason": "compiler-message", "message": private_value},
                [private_value],
            ]
            results[-1] = subprocess.CompletedProcess(
                [], 1, "\n".join(json.dumps(row) for row in failure_rows) + "\n" + private_value, "")
            diagnostics = io.StringIO()
            self.assertTrue(self.destination.is_file())
            before = self.destination.read_bytes()
            with patch(__name__ + ".subprocess.run", side_effect=results) as calls, contextlib.redirect_stderr(diagnostics):
                with self.assertRaisesRegex(Refusal, "^Cargo command failed: build$"):
                    build(self.adapter)
            self.assertEqual(calls.call_count, 4)
            self.assertEqual(self.destination.read_bytes(), before)
            self.assertEqual(diagnostics.getvalue(),
                             "error[E0000]: fictional guest compilation failed\n")
            self.assertNotIn(private_value, diagnostics.getvalue())

    def test_selected_release_and_cargo_compiler_mismatches(self):
        tool_file = self.root / ".tool-versions"
        tool_file.write_text("rust 7.8.9\nother 1\n")
        self.assertEqual(selected_release(tool_file), "7.8.9")
        for text in ("", "rust 7.8.9\nrust 7.8.9\n", "rust nightly\n"):
            tool_file.write_text(text)
            self.unchanged_refusal(lambda: selected_release(tool_file))
        for program in ("cargo", "rustc"):
            require_release(program + " 7.8.9 (fictional)\n", program, "7.8.9")
            self.unchanged_refusal(lambda: require_release(program + " 7.8.8", program, "7.8.9"))


if __name__ == "__main__":
    try:
        build(Path(__file__).absolute().parents[1])
    except (Refusal, OSError, ValueError, KeyError, TypeError) as error:
        print("Fastly Cargo packaging refused: " + str(error), file=sys.stderr)
        sys.exit(1)
