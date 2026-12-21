#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

compiler=$(mktemp)
trap 'rm -f "$compiler"' EXIT
curl -fsSL --retry 3 https://github.com/SrMessiSOL/rootbit/releases/download/v3.4.0/rootbit.pyz -o "$compiler"
echo "3e459fabd74b2efd16a5c4f7012262ab4fb64e1b624c21be1435d8fc99a1292c  $compiler" | shasum -a 256 -c -

"${PYTHON:-python3}" -I "$compiler" test src/swap.root swap.cases.json
"${PYTHON:-python3}" -I "$compiler" build src/swap.root
