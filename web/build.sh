#!/usr/bin/env bash
# Builds the guest map to dist/ from the dataset in public/data/ (python3 db.py export).
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v trunk >/dev/null; then
  echo "trunk fehlt: cargo install trunk --locked" >&2
  exit 1
fi

# Cache buster for worker, engine and dataset: a hash of everything that goes into them.
VERSION=$(cat crates/rzapp/public/data/manifest.json Cargo.toml Cargo.lock rust-toolchain.toml \
  crates/rzapp/rzworker_loader.js crates/rz{core,worker}/Cargo.toml crates/rz{core,worker}/src/*.rs \
  | sha256sum | cut -c1-16)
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

# The loader shows download progress in uncompressed bytes; servers only announce the compressed size.
BYTES=$(wc -c < crates/rzapp/dist/rzworker_bg.wasm)
sed -i "s/^const ENGINE_BYTES = 0;/const ENGINE_BYTES = $BYTES;/" crates/rzapp/dist/rzworker_loader.js
grep -q "^const ENGINE_BYTES = $BYTES;" crates/rzapp/dist/rzworker_loader.js

echo
echo "Fertig: crates/rzapp/dist/ (Version $VERSION, PUBLIC_URL=${PUBLIC_URL:-/})"
du -sh crates/rzapp/dist
