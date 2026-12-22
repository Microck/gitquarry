#!/usr/bin/env bash
# Build a Linux release binary against a fixed glibc and fail if the result
# needs a newer one. CI and the release workflow both use this script, so a
# compatibility regression fails a pull request before a tag exists.
#
# usage: scripts/build-linux-release.sh <x86_64|aarch64>-unknown-linux-gnu
set -euo pipefail

# Oldest glibc the released binaries support. 2.17 is the minimum for Rust's
# own *-linux-gnu targets, so going lower is not possible. Keep the install
# notes in README.md, npm/README.md and docs/ in sync with this value.
GLIBC_MIN=2.17

target="${1:?usage: $0 <target>}"
cd "$(dirname "$0")/.."

# Zig supplies the C compiler, linker and glibc stubs for both architectures.
# Linking with the host toolchain would tie the binary to the host's glibc.
# These tools produce the shipped binary, so pip must match each wheel by hash
# (x86_64 and aarch64 build hosts), not only by version.
# Keep the venv out of target/: CI restores that directory from a pruned cache.
venv="$(mktemp -d)"
trap 'rm -rf "$venv"' EXIT
python3 -m venv "$venv"
"$venv/bin/pip" install --quiet --only-binary :all: --require-hashes -r /dev/stdin <<'REQUIREMENTS'
cargo-zigbuild==0.25.1 \
  --hash=sha256:629980ec64a07528b21e0493efe88780fe7faec40a473e25fcbfcff65261b76d \
  --hash=sha256:1d6647f41e8557538f15504031eb1029ca61b7e6d892dcadb01bb03a15a3abd2
ziglang==0.17.1 \
  --hash=sha256:ea6cc5d87b033cf0aedfbc8f9549a908cae6c50ac31f1698188fa48a74524b54 \
  --hash=sha256:b7c5f02fccd40f89b999ee16a1f5ddced56e6182370f8affe494bcf8a28cf07e
REQUIREMENTS
PATH="$venv/bin:$PATH" cargo zigbuild --locked --release --target "${target}.${GLIBC_MIN}"

binary="target/${target}/release/gitquarry"
# readelf reads version requirements for any architecture, unlike running ldd.
required="$(readelf --version-info "$binary" | grep -oE 'GLIBC_[0-9.]+' | sed 's/GLIBC_//' | sort -Vu | tail -n 1)"
if [ "$(printf '%s\n' "$required" "$GLIBC_MIN" | sort -V | tail -n 1)" != "$GLIBC_MIN" ]; then
  echo "$binary needs glibc $required; the supported minimum is $GLIBC_MIN" >&2
  exit 1
fi
echo "$binary needs glibc $required (supported minimum: $GLIBC_MIN)"
