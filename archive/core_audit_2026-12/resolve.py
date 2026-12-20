#!/usr/bin/env python3
"""Replace search-tool redirect links in the results by their target, keeping the originals in results/*.orig.

Only hosts that are known redirectors are followed (vertexaisearch.cloud.google.com). A link that does not resolve
stays as it is and is listed; db.py drops such links when loading.
"""
import glob, json, os, shutil, time, urllib.request
HERE = os.path.dirname(os.path.abspath(__file__))
REDIRECT = ("vertexaisearch.cloud.google.com",)
cache = {}

def target(url):
    if url in cache: return cache[url]
    req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "Mozilla/5.0 (link check)"})
    try:
        with urllib.request.urlopen(req, timeout=20) as r: cache[url] = r.url
    except Exception as e:
        cache[url] = getattr(e, "url", None) if getattr(e, "url", url) != url else None
    time.sleep(0.5)
    return cache[url]

failed = 0
for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl"))):
    rows = [json.loads(l) for l in open(f, encoding="utf-8") if l.strip()]
    changed = False
    for g in rows:
        for p in g.get("positions") or []:
            if any(h in (p.get("source") or "") for h in REDIRECT):
                t = target(p["source"])
                if t and not any(h in t for h in REDIRECT):
                    p["source"], changed = t, True
                else:
                    failed += 1; print(f"nicht aufgelöst: {g['name']}: {p['source'][:90]}")
    if changed:
        if not os.path.exists(f + ".orig"): shutil.copy(f, f + ".orig")
        open(f, "w", encoding="utf-8").write("".join(json.dumps(g, ensure_ascii=False) + "\n" for g in rows))
print(f"{len(cache)} Weiterleitungen geprüft, {failed} nicht aufgelöst")
