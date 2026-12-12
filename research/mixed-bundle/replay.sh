#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
lab=research/mixed-bundle
./scripts/prepare.sh
for policy in research/failure-abi/source/policy*; do
    name=$(basename "$policy")
    if [[ ! -f "target/upstream${name#policy}.elf" ]]; then
        ./scripts/reference.sh
        break
    fi
done
"$lab/prepare.sh" "$@"
export CARGO_TARGET_DIR="$PWD/target/mixed-build"
export SDK_CLI="$CARGO_TARGET_DIR/debug/examples/cellc"
cargo build --locked --manifest-path "$lab/Cargo.toml" --example cellc
cargo run --locked --manifest-path "$lab/Cargo.toml"
cmp "$lab/evidence.json" target/mixed-review/evidence.json
node "$lab/check.mjs"
"$lab/verify.sh"
