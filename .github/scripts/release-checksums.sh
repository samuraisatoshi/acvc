#!/usr/bin/env bash
# Writes SHA256SUMS for a release and refuses a missing target: obsidian-vault/12-Scope-Docs/CD-ACVC-27-homebrew-tap.md
set -euo pipefail

dir="${1:?usage: release-checksums.sh <dist-dir> <tag>}"
tag="${2:?usage: release-checksums.sh <dist-dir> <tag>}"
targets="${TARGETS:-x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-apple-darwin}"

cd "$dir"
for target in $targets; do
    archive="acvc-${tag}-${target}.tar.gz"
    [ -s "$archive" ] || {
        echo "release checksums: missing archive $archive" >&2
        exit 1
    }
done
sha256sum acvc-*.tar.gz >SHA256SUMS
sha256sum -c SHA256SUMS
