#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
lab=$root/research/failure-abi
(cd "$lab" && sha256sum -c SHA256SUMS)
node_dir=$(mktemp -d "$root/target/mixed-receipts.XXXXXXXX")
echo "Offline verification directory $node_dir"
git archive "$(cat "$lab/baseline.rev")" | tar -x -C "$node_dir"
cd "$node_dir"
git init --quiet
export CARGO_TARGET_DIR="$node_dir/target"
ln -s "$root/.deps" .deps
mkdir -p target/artifacts
for policy in "$lab"/source/policy*; do
    name=$(basename "$policy")
    cp "$root/target/upstream${name#policy}.elf" target/
    builds=("$root"/target/mixed-review/signed*/"$name-build/lock.elf")
    test "${#builds[@]}" = 1
    cp "${builds[0]}" "target/artifacts/$name.elf"
done
git apply --unidiff-zero --check "$lab/node.patch"
git apply --unidiff-zero "$lab/node.patch"
cp "$lab"/signed*.json docs/
cargo test --locked --manifest-path node/Cargo.toml -- --test-threads=1 | tee target/receipt.log
grep -Fq 'test result: ok. 2 passed; 0 failed;' target/receipt.log
