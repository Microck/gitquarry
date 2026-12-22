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
venv=target/zigbuild-venv
python3 -m venv "$venv"
"$venv/bin/pip" install --quiet cargo-zigbuild==0.25.1 ziglang==0.17.1
PATH="$PWD/$venv/bin:$PATH" cargo zigbuild --locked --release --target "${target}.${GLIBC_MIN}"

binary="target/${target}/release/gitquarry"
# readelf reads version requirements for any architecture, unlike running ldd.
required="$(readelf --version-info "$binary" | grep -oE 'GLIBC_[0-9.]+' | sed 's/GLIBC_//' | sort -Vu | tail -n 1)"
if [ "$(printf '%s\n' "$required" "$GLIBC_MIN" | sort -V | tail -n 1)" != "$GLIBC_MIN" ]; then
  echo "$binary needs glibc $required; the supported minimum is $GLIBC_MIN" >&2
  exit 1
fi
echo "$binary needs glibc $required (supported minimum: $GLIBC_MIN)"
