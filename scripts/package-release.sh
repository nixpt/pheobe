#!/usr/bin/env bash
# Package an already-built release binary into the release tarball and write
# SHA256SUMS. Used by .github/workflows/publish.yml (job `binaries`).
#
#   scripts/package-release.sh <version> [target] [outdir]
#
# Expects target/release/pheobe (or $PHEOBE_BIN). Writes into <outdir>
# (default: dist/):
#   pheobe-<version>-<target>.tar.gz
#   SHA256SUMS            (sha256sum format: "<hex>  <file name>")
#
# Archive layout: one top-level directory, pheobe-<version>-<target>/, holding
#   pheobe  README.md  LICENSE-APACHE  LICENSE-MIT  BUILD-INFO
set -euo pipefail

version="${1:?usage: package-release.sh <version> [target] [outdir]}"
target="${2:-x86_64-unknown-linux-gnu}"
outdir="${3:-dist}"
bin="${PHEOBE_BIN:-target/release/pheobe}"
name="pheobe-${version}-${target}"

[ -x "$bin" ] || { echo "package-release: $bin not found; run cargo build --release first" >&2; exit 1; }

stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
mkdir -p "$stage/$name" "$outdir"

cp "$bin" "$stage/$name/pheobe"
cp README.md LICENSE-APACHE LICENSE-MIT "$stage/$name/"
{
  echo "version: $version"
  echo "target: $target"
  echo "commit: $(git rev-parse HEAD 2>/dev/null || echo unknown)"
  echo "rustc: $(rustc -V 2>/dev/null || echo unknown)"
} > "$stage/$name/BUILD-INFO"

# smoke: the packaged binary runs and reports this version
got="$("$stage/$name/pheobe" --version)"
case "$got" in
  *"$version"*) ;;
  *) echo "package-release: packaged binary reports '$got', expected $version" >&2; exit 1 ;;
esac

tar -C "$stage" -czf "$outdir/$name.tar.gz" "$name"
(cd "$outdir" && sha256sum -- "$name.tar.gz" > SHA256SUMS)
tar -tzf "$outdir/$name.tar.gz"
cat "$outdir/SHA256SUMS"
