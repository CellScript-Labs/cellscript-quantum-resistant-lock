#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the CellScript Git checkout}")
: "${CELLC:?use the absolute path built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
base=$(realpath -m "${COVERAGE_CACHE:-$repo/target/deployed-review}")
export COVERAGE_CACHE="$base"
export REFERENCE_DIR=${REFERENCE_DIR:-"$repo/target"}
mkdir -p "$base"
temp=$(mktemp -d "$base/deployed.XXXXXXXX")
trap 'rm -r -- "$temp"' EXIT
git clone --quiet --shared --no-checkout "$repo" "$temp/repo"
cd "$temp/repo"
git checkout --quiet "$(cat "$lab/fixtures.rev")" -- research/resolved-group research/wallet-coverage research/authoring-v16 research/operation-review
ln -s "$repo/.deps" .deps
cmp "$lab/compiler.rev" research/operation-review/compiler.rev
cp "$lab/compiler.rev" research/resolved-group/compiler.rev
# The current Profile can own a vector of fields. Reuse requires an explicit clone.
sed -i 's/, owner, profile)?/, owner, profile.clone())?/g' research/resolved-group/coverage.rs
test "$(grep -c 'profile.clone()' research/resolved-group/coverage.rs)" == 3
case "${2:-}" in
    '') [[ $# == 1 ]]
        cp "$lab"/receipts/* research/resolved-group/repeat/
        research/resolved-group/replay.sh "$compiler" --repeat ;;
    --fresh) [[ $# == 2 ]]
        research/resolved-group/replay.sh "$compiler" --fresh | tee "$temp/fresh.log"
        dir=$(sed -n 's/^Fresh receipts //p' "$temp/fresh.log")
        test -s "$dir/coverage.jsonl"
        cp "$dir/"{signed*.json,coverage.jsonl} research/resolved-group/repeat/ ;;
    *) exit 2 ;;
esac
git apply --unidiff-zero --whitespace=error-all "$lab/deployment.patch"
for mode in compiled independent; do
    for source in research/authoring-v16/source/policy*; do
        pkg=$(basename "$source")
        path="$temp/$mode/$pkg"
        mkdir -p "$path"
        (cd research/authoring-v16/source && "$CELLC" "$pkg" --entry-lock unlock \
            --target riscv64-elf --target-profile ckb --artifact-assurance "$mode" -o "$path/lock.elf")
        if [[ $mode == independent ]]; then
            cmp "$path/lock.elf" "$temp/compiled/$pkg/lock.elf"
            "$CELLC" verify-artifact "$path/lock.elf"
        fi
        "$CELLC" gen-builder --target typescript --metadata "$path/lock.elf.meta.json" -o "$path/sdk"
    done
    (cd research/wallet-coverage && node --experimental-strip-types check.mjs "$temp/$mode")
done
cmp "$temp/"{compiled,independent}/review.json
if [[ ${2:-} == --fresh ]]; then
    cp "$temp/compiled/review.json" "$dir/"
else
    cmp "$lab/review.json" "$temp/compiled/review.json"
fi
