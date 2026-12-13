#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
compiler=$(realpath "${1:?pass the CellScript checkout}")
: "${CELLC:?set CELLC to the absolute path of cellc built at compiler.rev}"
base=$(realpath -m "${COVERAGE_CACHE:-$repo/target/resolved-group}")
mkdir -p "$base"
stage=$(mktemp -d "$base/driver.XXXXXXXX")
trap 'rm -r -- "$stage"' EXIT
git -C "$repo" archive "$(cat "$lab/driver.rev")" | tar -x -C "$stage"
cd "$stage"
ln -s "$repo/.deps" .deps
prior=research/authoring-v16/signed
(cd "$prior" && sha256sum --check receipts.sha256)
mkdir -p target/deps/cellscript target/artifacts
git -C "$compiler" archive "$(cat "$lab/compiler.rev")" | tar -x -C target/deps/cellscript
sed -i 's@../.deps/cellscript/@../target/deps/cellscript/@; /\[dev-dependencies\]/a cellscript-artifact-checker = { path = "../target/deps/cellscript/crates/cellscript-artifact-checker" }' node/Cargo.toml
cp "$lab/node.lock" node/Cargo.lock
cp "$lab/coverage.rs" node/src/
sed -i '1a #[path = "coverage.rs"] mod coverage;
 /messages.push(hex0x(\&msg));/a\        coverage::check(ctx, tx, head, translated, MESSAGE_DOMAIN, msg)?;
' node/src/receipts.rs
test "$(grep -c 'coverage::check' node/src/receipts.rs)" -eq 1
export CARGO_TARGET_DIR="$base/cache"
export ARTIFACT_DIR="$stage/target/compiled"
node research/authoring-v16/verify.mjs
while read -r hash file; do
  case "$file" in
    target/upstream*.elf) cp "${REFERENCE_DIR:-$repo/target}/$(basename "$file")" "$file" ;;
    target/artifacts/policy*.elf) cp "$ARTIFACT_DIR/$(basename "$file" .elf)-unlock.elf" "$file" ;;
    *) exit 2 ;;
  esac
done < "$prior/programs.sha256"
sha256sum --check "$prior/programs.sha256"
export RUN_DIR="$stage/receipts"
mkdir "$RUN_DIR"
case "${2:-}" in
  --fresh)
    : "${CKB_BIN:?supply the pinned local integration binary}"
    test "$(git -C .deps/ckb rev-parse HEAD)" = "$(cat node/ckb.rev)"
    cargo run --locked --manifest-path node/Cargo.toml ;;
  --repeat) (cd "$lab/repeat" && sha256sum --check receipts.sha256)
    cp "$lab/repeat/"*.json "$RUN_DIR/" ;;
  '') cp "$prior/"*.json "$RUN_DIR/" ;;
  *) exit 2 ;;
esac
for file in "$RUN_DIR"/signed*.json; do
  node --input-type=module - "$file" "${2:-}" <<'JS'
import {strict as assert} from 'node:assert'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'
const report = JSON.parse(readFileSync(process.argv[2]))
assert.equal(report.revision,readFileSync('node/ckb.rev','utf8').trim())
assert.equal(report.binary_sha256,process.argv[3]==='--fresh' ? '0x'+createHash('sha256').update(readFileSync(process.env.CKB_BIN)).digest('hex') : '0x1324c336361f7293914cccd691ce9fe249a122b49a02800d82607a49c6f9644b')
JS
done
cargo test --locked --manifest-path node/Cargo.toml receipts::replay_fresh_chain -- --ignored --exact | tee replay.log
grep -Fq 'test result: ok. 1 passed; 0 failed;' replay.log
test "$(wc -l < "$RUN_DIR/coverage.jsonl")" -eq 6
if [[ ${2:-} == --fresh ]]; then
  output=$(mktemp -d "$base/receipts.XXXXXXXX")
  cp "$RUN_DIR"/{signed*.json,coverage.jsonl} "$output/"
  printf 'Fresh receipts %s\n' "$output"
else
  source_dir=$lab
  if [[ ${2:-} == --repeat ]]; then source_dir="$lab/repeat"; fi
  cmp "$source_dir/coverage.jsonl" "$RUN_DIR/coverage.jsonl"
  echo 'Reproduced all 6 signer records.'
fi
