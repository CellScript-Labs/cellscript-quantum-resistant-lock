#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/../.."
root=$PWD
trial=$(realpath "${1:?supply the Trial directory printed by replay.sh}")
case "$trial" in "$root"/target/failure-abi.*) ;; *) echo 'Unrecognized trial directory' >&2; exit 2 ;; esac
test "$(dirname "$trial")" = "$root/target"
arm=control
if [[ -e "$trial/docs/failure-report.json" ]]; then arm=candidate; fi
lab="$root/research/failure-abi"
cd "$trial"
export CARGO_TARGET_DIR="$trial/target"
export COST_FILE=$(mktemp "$trial/target/cost.XXXXXXXX")
git apply --unidiff-zero --check "$lab/cost.patch"
git apply --unidiff-zero "$lab/cost.patch"
trap 'git apply --unidiff-zero -R "$lab/cost.patch"' EXIT
cargo test --locked --test replay -- --test-threads=1 --skip selected_predicate_in_ckb_vm
echo "Trace $COST_FILE"
cmp "$lab/$arm/cycles.jsonl" "$COST_FILE"
