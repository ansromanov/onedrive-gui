#!/usr/bin/env bash
# Writes the release version X.Y.Z into the version files; scripts/release-pr.sh calls it.
set -euo pipefail
v="${1:?usage: set-version.sh X.Y.Z}"
perl -0pi -e 's/^version = "[^"]+"/version = "'"$v"'"/m' daemon/Cargo.toml
cargo update --manifest-path daemon/Cargo.toml --workspace --quiet
sed -i -e "s/^pkgver=.*/pkgver=$v/" -e 's/^pkgrel=.*/pkgrel=1/' packaging/arch/PKGBUILD
