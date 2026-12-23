#!/usr/bin/env bash
# Use independent build trees so neither build can reuse the other's artifacts.
set -euo pipefail
cd "$(dirname "$0")"
base=$(git rev-parse --verify --end-of-options "${1:?provide a base revision}^{commit}")
head=$(git rev-parse --verify --end-of-options "${2:?provide a candidate revision}^{commit}")
out="$PWD/target/replay"
mkdir -p "$out"
work=$(mktemp -d)
trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$work"' EXIT
build() {
  local dir="$work/$1"
  mkdir -p "$dir"
  git archive "$2" Cargo.toml Cargo.lock src | tar -xf - -C "$dir"
  (cd "$dir" && cargo build-sbf --tools-version v1.56 --arch v3 -- --locked)
  cp "$dir/target/deploy/swap_preview.so" "$out/$1.so"
}
build base "$base"
build candidate "$head"
if [[ ${3:-} != --build-only ]]; then
  BASE_SHA="$base" PR_SHA="$head" python3 report.py
fi
