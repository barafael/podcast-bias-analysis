// Starts the corpus worker (crates/rzworker), which Trunk builds as a no-modules script. The query
// string (?v=<build>) is passed on so a new deploy never mixes with cached files of an older one.
//
// Downloads the engine itself to report real progress, and keeps it in Cache Storage: GitHub Pages
// lets browsers cache files for only ten minutes.
const ENGINE_BYTES = 0; // uncompressed size, filled in by web/build.sh; 0 = unknown
const VERSION = self.location.search;
const CACHE = "gaestekarte-engine";

function report(phase, done, total, cached) {
  self.postMessage(
    JSON.stringify({ type: "progress", phase, done, total, cached: !!cached }),
  );
}

async function openCache() {
  // Local builds all share the version "dev", so a cached engine could be an outdated one.
  if (!self.caches || !VERSION || VERSION === "?v=dev") return null;
  return caches.open(CACHE).catch(() => null);
}

async function store(cache, url, response) {
  try {
    await cache.put(url, response);
    for (const old of await cache.keys()) {
      if (old.url !== url) await cache.delete(old);
    }
  } catch (_) {
    // No space or private mode: the engine is simply downloaded again next time.
  }
}

async function engine() {
  const url = new URL("./rzworker_bg.wasm" + VERSION, self.location.href).href;
  const cache = await openCache();
  let response = cache && (await cache.match(url).catch(() => undefined));
  const cached = !!response;
  report("engine", 0, ENGINE_BYTES, cached);
  if (!response) {
    response = await fetch(url);
    if (!response.ok)
      throw new Error("rzworker_bg.wasm: HTTP " + response.status);
    if (cache) store(cache, url, response.clone());
  }
  let done = 0,
    last = 0;
  const counter = new TransformStream({
    transform(chunk, out) {
      done += chunk.byteLength;
      const now = performance.now();
      if (now - last > 80) {
        last = now;
        report("engine", done, ENGINE_BYTES, cached);
      }
      out.enqueue(chunk);
    },
    flush() {
      report("engine", done, done, cached);
      report("start", 0, 0, cached);
    },
  });
  return new Response(response.body.pipeThrough(counter), {
    headers: { "Content-Type": "application/wasm" },
  });
}

(async () => {
  try {
    importScripts("./rzworker.js" + VERSION);
    await wasm_bindgen({ module_or_path: engine() });
  } catch (e) {
    self.postMessage(
      JSON.stringify({ type: "failed", error: String((e && e.message) || e) }),
    );
  }
})();
