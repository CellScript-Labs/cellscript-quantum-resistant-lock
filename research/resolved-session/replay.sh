#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?provide the CellScript checkout}")
sdk=$(realpath "${2:?provide the CKB Rust SDK checkout}")
: "${CELLC:?provide the absolute path to cellc built at compiler.rev}"
[[ "$CELLC" = /* && -x "$CELLC" ]]
export SDK_CLI="$CELLC"
unset PRIOR_REVIEWS
case "${3:-}" in
    '') [[ $# == 2 ]]; (cd "$lab/receipts" && sha256sum -c receipts.sha256) ;;
    --fresh) [[ $# == 3 ]]; : "${CKB_BIN:?provide the pinned CKB binary}" ;;
    *) exit 2 ;;
esac
base=$(realpath -m "${SESSION_CACHE:-$repo/target/resolved-session}")
mkdir -p "$base"
stage=$(mktemp -d "$base/driver.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/driver.rev")" | tar -x -C "$stage"
cd "$stage"
ln -s "$repo/.deps" .deps
mkdir -p target/mixed-deps/{cellscript,ckb-sdk-rust} target/artifacts
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C target/mixed-deps/cellscript
git -C "$sdk" archive "$(cat research/mixed-bundle/sdk.rev)" | tar -x -C target/mixed-deps/ckb-sdk-rust
cp research/mixed-bundle/src/main.rs node/src/bundle.rs
cp "$lab/session.rs" node/src/
cp "$lab/node.lock" node/Cargo.lock
git apply --unidiff-zero --whitespace=error-all "$lab/driver.patch"
export CARGO_TARGET_DIR="$base/cache"
export ARTIFACT_DIR="$stage/target/compiled"
node research/authoring-v16/verify.mjs
prior=research/authoring-v16/signed/programs.sha256
while read -r hash file; do
    case "$file" in
        target/upstream*.elf) cp "${REFERENCE_DIR:-$repo/target}/$(basename "$file")" "$file" ;;
        target/artifacts/policy*.elf) cp "$ARTIFACT_DIR/$(basename "$file" .elf)-unlock.elf" "$file" ;;
        *) exit 2 ;;
    esac
done < "$prior"
sha256sum -c "$prior"
export RUN_DIR="$stage/run"
mkdir "$RUN_DIR"
if [[ ${3:-} == --fresh ]]; then
    test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
    cargo run --locked --manifest-path node/Cargo.toml
    mv "$RUN_DIR/replay" "$RUN_DIR/live"
else
    for saved in "$lab/receipts"/signed*.json; do
        [[ "$saved" == *-sessions.json ]] || cp "$saved" "$RUN_DIR/"
    done
    export PRIOR_REVIEWS="$lab/receipts"
fi
cargo test --locked --manifest-path node/Cargo.toml receipts::replay_fresh_chain -- --ignored --exact | tee replay.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' replay.log
mkdir evidence
for path in "$RUN_DIR"/signed*.json; do
    file=$(basename "$path")
    cp "$path" evidence/
    for i in 0 1; do
        rows="$RUN_DIR/replay/$file/$i/sessions.json"
        name="${file%.json}-step-$i-sessions.json"
        if [[ ${3:-} == --fresh ]]; then
            cmp "$RUN_DIR/live/$file/$i/sessions.json" "$rows"
        fi
        cp "$rows" "evidence/$name"
    done
done
cp "$lab/check.mjs" research/wallet-coverage/check-sessions.mjs
node --experimental-strip-types research/wallet-coverage/check-sessions.mjs "${3:-}"
if [[ ${3:-} == --fresh ]]; then
    output=$(mktemp -d "$base/observed.XXXXXXXX")
    cp evidence/*.json "$output/"
    (cd "$output" && sha256sum *.json >receipts.sha256)
    printf 'New evidence in %s\n' "$output"
fi
