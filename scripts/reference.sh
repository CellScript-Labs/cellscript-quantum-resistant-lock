#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
./scripts/prepare.sh
./scripts/zig.sh
cd .deps/quantum
unset CARGO_TARGET_DIR
export RUSTUP_TOOLCHAIN=1.85.1
mkdir -p build/release "$root/target"
llvm="$(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin"
make -C contracts/sphincs-all-in-one-lock TOP="$PWD" MODE=release BUILD_DIR=build/release CLANG="$root/scripts/riscv-clang" AR="$llvm/llvm-ar" OBJCOPY="$llvm/llvm-objcopy" CARGO_ARGS=--locked \
  CUSTOM_RUSTFLAGS="-C debug-assertions --remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/quantum" build
cp build/release/sphincs-all-in-one-lock "$root/target/upstream.elf"
sha256sum "$root/target/upstream.elf"
