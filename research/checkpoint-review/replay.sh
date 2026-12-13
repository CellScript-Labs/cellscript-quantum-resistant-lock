#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
base=$(realpath -m "${SESSION_CACHE:-$repo/target/checkpoint-review}")
mkdir -p "$base"
export SESSION_CACHE="$base"
scratch=$(mktemp -d "$base/session.XXXXXXXX")
trap 'rm -r -- "$scratch"' EXIT
compiler=$(realpath "${1:?provide the CellScript checkout}")
sdk=$(realpath "${2:?provide the CKB Rust SDK checkout}")
case "${3:-}" in
    '') [[ $# == 2 ]] ;;
    --fresh) [[ $# == 3 ]] ;;
    *) exit 2 ;;
esac
git clone -q --shared --no-checkout "$repo" "$scratch/repo"
cd "$scratch/repo"
driver=research/resolved-session
git checkout -q "$(cat "$lab/driver.rev")" -- "$driver"
git apply --unidiff-zero --whitespace=error-all "$lab/checkpoint.patch"
cp "$lab/compiler.rev" "$driver/"
ln -s "$repo/.deps" .deps
export REFERENCE_DIR="${REFERENCE_DIR:-$repo/target}"
if [[ ${3:-} == --fresh ]]; then
    "$driver/replay.sh" "$compiler" "$sdk" --fresh
else
    mv "$driver/receipts" "$scratch/previous"
    cp -R "$lab/receipts" "$driver/"
    "$driver/replay.sh" "$compiler" "$sdk"
fi
