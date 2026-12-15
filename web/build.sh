#!/usr/bin/env bash
# Builds the guest map to dist/. Export the dataset first (python3 export.py) so
# public/data/ contains the current database state.
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v trunk >/dev/null; then
  echo "trunk fehlt: cargo install trunk --locked" >&2
  exit 1
fi

# Cache buster for worker and dataset: content hash from manifest.json.
VERSION=$(python3 -c 'import json;print(json.load(open("crates/rzapp/public/data/manifest.json"))["version"])')
export RZ_BUILD="$VERSION"

# GitHub Pages serves under /<repo>/; "/" is correct locally. Caller can override
# Set path via PUBLIC_URL (see .github/workflows/pages.yml).
ARGS=(build --release)
if [[ -n "${PUBLIC_URL:-}" ]]; then
  ARGS+=(--public-url "$PUBLIC_URL")
fi

echo "Baue Gästekarte $VERSION …"
(cd crates/rzapp && trunk "${ARGS[@]}")

# Ship the SurrealDB worker without symbol names (38 MB -> 26 MB, gzip 8.5 -> 7.3 MB).
# Cargo strips only debuginfo (strip = "debuginfo") because strip = true also removes the
# target_features section expected by wasm-bindgen. Names are removed afterwards by
# strip_wasm.py byte-exactly (wasm-opt would re-encode). The worker has no SRI attribute.
python3 -I strip_wasm.py crates/rzapp/dist/rzworker_bg.wasm

echo
echo "Fertig: crates/rzapp/dist/ (Version $VERSION, PUBLIC_URL=${PUBLIC_URL:-/})"
du -sh crates/rzapp/dist
