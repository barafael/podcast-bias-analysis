"""Small client for the abgeordnetenwatch.de API v2 (CC0), cached on disk."""
import json, os, time, urllib.parse, urllib.request, hashlib
BASE = "https://www.abgeordnetenwatch.de/api/v2/"
CACHE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "aw_cache")
os.makedirs(CACHE, exist_ok=True)

def get(path, **params):
    url = BASE + path + ("?" + urllib.parse.urlencode(params) if params else "")
    f = os.path.join(CACHE, hashlib.sha1(url.encode()).hexdigest() + ".json")
    if os.path.exists(f):
        return json.load(open(f))
    req = urllib.request.Request(url, headers={"User-Agent": "podcast-research-validation"})
    for attempt in range(6):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                d = json.load(r)
            break
        except Exception:
            if attempt == 5: raise
            time.sleep(15 * (attempt + 1))
    json.dump(d, open(f, "w"))
    time.sleep(1.2)
    return d

def all_pages(path, **params):
    out, start = [], 0
    while True:
        d = get(path, range_start=start, range_end=1000, **params)
        out += d["data"]
        if len(d["data"]) < 1000: return out
        start += 1000
