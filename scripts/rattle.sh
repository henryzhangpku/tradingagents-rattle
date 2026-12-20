#!/usr/bin/env bash
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$root/build"
cd "${RATTLE_DIR:?Set RATTLE_DIR to the rattle subdirectory containing bootstrap.sh}"
libs=(core os access heap global alloc std)
args=()
targets=()
for lib in "${libs[@]}"; do
    args+=("$lib=bazel-bin/library/$lib/$lib.rti")
    targets+=("//library/$lib")
done
bazel build --output_groups=code "${targets[@]}"
build/rattle build --unproved --crate-name research --output "$root/build/research" \
    --library-crates core,os,access,heap,global,alloc,std "${args[@]}" \
    "research=$root/src/main.rt,core,std"
