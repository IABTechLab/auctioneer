#!/usr/bin/env bash
set -euo pipefail
package=crates/auctioneer-adapter-fastly/pkg/auctioneer.tar.gz
if [ ! -f "$package" ]; then
  echo "::error::fastly compute build did not produce $package"
  exit 1
fi
bytes=$(wc -c < "$package" | tr -d '[:space:]')
echo "fastly package: ${bytes} bytes (ceiling ${FASTLY_PACKAGE_MAX_BYTES})"
echo "bytes=${bytes}" >> "$GITHUB_OUTPUT"
{
  echo "### Fastly artifact size"
  echo
  echo "| package | bytes | ceiling |"
  echo "| --- | ---: | ---: |"
  echo "| \`auctioneer.tar.gz\` | ${bytes} | ${FASTLY_PACKAGE_MAX_BYTES} |"
} >> "$GITHUB_STEP_SUMMARY"
if [ "$bytes" -gt "$FASTLY_PACKAGE_MAX_BYTES" ]; then
  echo "::error::fastly package is ${bytes} bytes, over the ${FASTLY_PACKAGE_MAX_BYTES}-byte ceiling"
  exit 1
fi

# Inspect the actual vendor archive without extracting it. Source relocation
# does not change Fastly's package member names or canonical manifest bytes.
python3 - "$package" <<'PY'
from pathlib import Path
import sys
import tarfile

adapter = Path("crates/auctioneer-adapter-fastly")
expected = {
    "auctioneer/fastly.toml": adapter / "fastly.toml",
    "auctioneer/bin/main.wasm": adapter / "bin/main.wasm",
}
with tarfile.open(sys.argv[1], "r:gz") as archive:
    members = archive.getmembers()
    names = [member.name.rstrip("/") for member in members]
    if len(names) != len(set(names)):
        raise SystemExit("duplicate Fastly package member")
    regular = {member.name: member for member in members if member.isfile()}
    if set(regular) != set(expected):
        raise SystemExit("unexpected Fastly package files")
    for member in members:
        if member.isdir() and member.name.rstrip("/") in {"auctioneer", "auctioneer/bin"}:
            continue
        if not member.isfile() or member.name not in expected:
            raise SystemExit("unsafe Fastly package member")
    for name, source in expected.items():
        with archive.extractfile(regular[name]) as stream:
            content = stream.read()
        if content != source.read_bytes():
            raise SystemExit("Fastly package differs from canonical build output: " + name)
        if name.endswith(".wasm") and not content.startswith(b"\0asm\x01\0\0\0"):
            raise SystemExit("Fastly package guest is not WASM")
        print("verified Fastly package member:", name)
PY
