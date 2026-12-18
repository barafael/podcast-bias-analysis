// Starts the corpus worker (crates/rzworker), which Trunk builds as a no-modules script. The query
// string (?v=<build>) is passed on so a new deploy never mixes with cached files of an older one.
//
// Downloads engine and dataset at the same time and keeps both in Cache Storage: GitHub Pages lets
// browsers cache files for only ten minutes. web/build.sh packs them with brotli, which Pages does
// not offer; crates/rzunpack decodes them here.
const ENGINE_BYTES = 0; // size of rzworker_bg.wasm.br, filled in by web/build.sh; 0 = not packed
const VERSION = self.location.search;
const CACHE = "gaestekarte-engine";
const here = (path) => new URL(path + VERSION, self.location.href).href;

function report(phase, done, total, cached) {
  self.postMessage(
    JSON.stringify({ type: "progress", phase, done, total, cached: !!cached }),
  );
}

async function get(path) {
  const response = await fetch(here(path));
  if (!response.ok) throw new Error(path + ": HTTP " + response.status);
  return response;
}

async function openCache() {
  // Local builds all share the version "dev", so a cached engine could be an outdated one.
  if (!self.caches || !VERSION || VERSION === "?v=dev") return null;
  return caches.open(CACHE).catch(() => null);
}

// Puts a file into the cache and drops those of older versions.
async function store(cache, path, response) {
  try {
    await cache.put(here(path), response);
    for (const old of await cache.keys()) {
      if (new URL(old.url).search !== VERSION) await cache.delete(old);
    }
  } catch (_) {
    // No space or private mode: the file is simply downloaded again next time.
  }
}

let decoder = null; // the compiled rzunpack module, shared by both downloads

// Decodes a brotli stream; `onbytes` hears how many compressed bytes have arrived.
async function unpack(response, onbytes) {
  decoder ??= get("./rzunpack.wasm")
    .then((r) => r.arrayBuffer())
    .then((b) => WebAssembly.compile(b));
  const { exports: x } = await WebAssembly.instantiate(await decoder);
  let done = 0;
  return response.body.pipeThrough(
    new TransformStream({
      transform(chunk, out) {
        done += chunk.byteLength;
        if (onbytes) onbytes(done);
        // Calls may grow the memory, so every access needs a fresh view.
        const at = x.input(chunk.byteLength);
        new Uint8Array(x.memory.buffer).set(chunk, at);
        const n = x.push();
        if (n < 0) throw new Error("beschädigter Download");
        if (n > 0) {
          const from = x.output();
          out.enqueue(new Uint8Array(x.memory.buffer).slice(from, from + n));
        }
      },
      flush() {
        if (x.finish() < 0) throw new Error("unvollständiger Download");
      },
    }),
  );
}

async function engine(cache) {
  const path = "./rzworker_bg.wasm";
  const hit = cache && (await cache.match(here(path)).catch(() => undefined));
  report("engine", 0, ENGINE_BYTES, hit);
  if (hit) return hit;
  let response;
  if (ENGINE_BYTES) {
    let last = 0;
    const body = await unpack(await get(path + ".br"), (done) => {
      const now = performance.now();
      if (now - last < 80 && done < ENGINE_BYTES) return;
      last = now;
      report("engine", done, ENGINE_BYTES);
    });
    response = new Response(body, {
      headers: { "Content-Type": "application/wasm" },
    });
  } else {
    response = await get(path);
  }
  if (cache) store(cache, path, response.clone());
  return response;
}

// The dataset as a map from path to text. Packed, it is one file: the manifest's files in order.
async function corpus(cache) {
  const path = "./data/corpus";
  const manifest = get("./data/manifest.json").then((r) => r.text());
  let response =
    cache && (await cache.match(here(path)).catch(() => undefined));
  if (!response) {
    response = new Response(await unpack(await get(path + ".br")));
    if (cache) store(cache, path, response.clone());
  }
  const bytes = new Uint8Array(await response.arrayBuffer());
  const files = new Map([["manifest.json", await manifest]]);
  const text = new TextDecoder();
  let at = 0;
  for (const f of JSON.parse(await manifest).files) {
    files.set(f.path, text.decode(bytes.subarray(at, at + f.bytes)));
    at += f.bytes;
  }
  if (at !== bytes.length) throw new Error("Datensatz unvollständig");
  return files;
}

// Called by the worker while it loads what the maps can do without. A message to ourselves instead
// of setTimeout, which browsers slow down to 4 ms.
const channel = new MessageChannel();
const paused = [];
channel.port1.onmessage = () => paused.shift()();
self.rzPause = () =>
  new Promise((resolve) => {
    paused.push(resolve);
    channel.port2.postMessage(0);
  });

(async () => {
  try {
    const cache = await openCache();
    const wasm = engine(cache);
    const files = ENGINE_BYTES ? corpus(cache) : null;
    if (files) files.catch(() => {}); // reported when the worker asks for a file
    // Called by the worker for each dataset file.
    self.rzFile = async (path) => {
      if (!files) return (await get("./data/" + path)).text();
      const text = (await files).get(path);
      if (text === undefined) throw new Error(path + " fehlt im Datensatz");
      return text;
    };
    importScripts("./rzworker.js" + VERSION);
    const module = await WebAssembly.compileStreaming(await wasm);
    report("start", 0, 0);
    await wasm_bindgen({ module_or_path: module });
  } catch (e) {
    self.postMessage(
      JSON.stringify({ type: "failed", error: String((e && e.message) || e) }),
    );
  }
})();
