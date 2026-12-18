#!/usr/bin/env bash
# Builds the guest map to dist/ from the dataset in public/data/ (python3 db.py export).
set -euo pipefail

cd "$(dirname "$0")"

if ! command -v trunk >/dev/null; then
	echo "trunk fehlt: cargo install trunk --locked" >&2
	exit 1
fi

if ! command -v brotli >/dev/null; then
	echo "brotli fehlt (Paket \"brotli\" der Distribution)" >&2
	exit 1
fi

# Cache buster for worker, engine and dataset: a hash of everything that goes into them.
VERSION=$(cat crates/rzapp/public/data/manifest.json Cargo.toml Cargo.lock rust-toolchain.toml \
	crates/rzapp/rzworker_loader.js crates/rz{core,worker,unpack}/Cargo.toml crates/rz{core,worker,unpack}/src/*.rs |
	sha256sum | cut -c1-16)
export RZ_BUILD="$VERSION"

# GitHub Pages serves under /<repo>/; "/" is correct locally. Caller can override
# Set path via PUBLIC_URL (see .github/workflows/pages.yml).
ARGS=(build --release)
if [[ -n "${PUBLIC_URL:-}" ]]; then
	ARGS+=(--public-url "$PUBLIC_URL")
fi

echo "Baue Gästekarte $VERSION …"
(cd crates/rzapp && trunk "${ARGS[@]}")

# Ship the SurrealDB worker without symbol names, which take up about a third.
# Cargo strips only debuginfo (strip = "debuginfo") because strip = true also removes the
# target_features section expected by wasm-bindgen. Names are removed afterwards by
# strip_wasm.py byte-exactly (wasm-opt would re-encode). The worker has no SRI attribute.
python3 -I strip_wasm.py crates/rzapp/dist/rzworker_bg.wasm

# Pack engine and dataset with brotli (GitHub Pages only offers gzip: 5.7 MB instead of 3.7 MB for
# the engine). The dataset becomes one file, the manifest's files in order; see rzworker_loader.js.
DIST=crates/rzapp/dist
cargo build --release --target wasm32-unknown-unknown -p rzunpack
cp target/wasm32-unknown-unknown/release/rzunpack.wasm "$DIST/rzunpack.wasm"
brotli --force --quality=11 --lgwin=24 "$DIST/rzworker_bg.wasm"
python3 -I -c '
import json, sys
data = sys.argv[1]
for f in json.load(open(data + "/manifest.json"))["files"]:
    text = open(data + "/" + f["path"], "rb").read()
    assert len(text) == f["bytes"], f["path"]
    sys.stdout.buffer.write(text)
' "$DIST/data" | brotli --force --quality=11 --lgwin=24 --output="$DIST/data/corpus.br"

# The loader shows download progress and needs the total.
BYTES=$(wc -c <"$DIST/rzworker_bg.wasm.br")
sed -i "s/^const ENGINE_BYTES = 0;/const ENGINE_BYTES = $BYTES;/" "$DIST/rzworker_loader.js"
grep -q "^const ENGINE_BYTES = $BYTES;" "$DIST/rzworker_loader.js"
sed -i "s/rzworker_loader.js?v=dev/rzworker_loader.js?v=$VERSION/" "$DIST/index.html"
grep -q "rzworker_loader.js?v=$VERSION" "$DIST/index.html"
# plot3d.js must match the app; its name has no hash, so browsers could keep an old one.
PLOT=$(sha256sum "$DIST/plot3d.js" | cut -c1-16)
sed -i "s/src=\"plot3d.js\"/src=\"plot3d.js?v=$PLOT\"/" "$DIST/index.html"
grep -q "plot3d.js?v=$PLOT" "$DIST/index.html"

echo
echo "Fertig: crates/rzapp/dist/ (Version $VERSION, PUBLIC_URL=${PUBLIC_URL:-/})"
du -sh crates/rzapp/dist
