#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
lab=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$lab/../.." && pwd)
source_repo=${MLDSA_REPO:-"$repo/../cellscript-mldsa-falcon"}
pin=$(cat "$lab/observer.rev")
test "$(git -C "$source_repo" rev-parse --verify "$pin^{commit}")" = "$pin"
mkdir -p "$repo/target"
build=$(mktemp -d "$repo/target/observer.XXXXXXXX")
trap 'rm -r -- "$build"' EXIT
path=research/guest-reads-v17
git -C "$source_repo" archive "$pin" "$path"/{compiler.rev,run.sh,guest.rs,sdk.sh,audit.mjs} | tar -xf - -C "$build"
cmp "$lab/compiler.rev" "$build/$path/compiler.rev"
bash "$build/$path/run.sh" "$lab" "$@"
