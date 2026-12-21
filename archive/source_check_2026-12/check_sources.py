#!/usr/bin/env python3
"""Fetch every link the current standings cite and check quotes against the page text (December 2026).

Writes links.json (one entry per URL: status, final URL, class) and report.md. Pages fetched for quotes are cached in
cache/ (not committed). At most one request at a time per host, with a pause; a generic User-Agent.
Classes: ok, tot (404/410), blockiert (401/403/429/451: the site refuses automated requests, not necessarily dead),
fehler (other 4xx/5xx), nicht_erreichbar (DNS, timeout, TLS), startseite (redirected to the site's front page).
"""
import collections, concurrent.futures as cf, gzip, hashlib, html, json, os, re, sys, threading, time, urllib.parse
import urllib.request, zlib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

UA = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130 Safari/537.36 link-check"
CACHE = os.path.join(HERE, "cache")
OUT = os.path.join(HERE, "links.json")
os.makedirs(CACHE, exist_ok=True)

def norm(t):
    t = html.unescape(t).replace("\xad", "").lower()
    t = re.sub(r"[„“”‚‘’'\"«»›‹]", "", t)
    t = re.sub(r"[–—‑-]", "-", t)
    return re.sub(r"\s+", " ", t).strip()

def page_text(raw):
    raw = re.sub(r"(?is)<(script|style|noscript)[^>]*>.*?</\1>", " ", raw)
    return norm(re.sub(r"(?s)<[^>]+>", " ", raw))

def ascii_url(url):
    """Percent-encode non-ASCII characters and spaces, as a browser does."""
    return urllib.parse.quote(url, safe=":/?#[]@!$&'()*+,;=%~")

def fetch(url, want_text, timeout=25):
    req = urllib.request.Request(ascii_url(url), headers={"User-Agent": UA, "Accept-Language": "de,en;q=0.8",
                                               "Accept-Encoding": "gzip, deflate"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            final, status = r.url, r.status
            body = r.read(3_000_000) if want_text else b""
            enc = r.headers.get("Content-Encoding", "")
            if enc in ("gzip", "deflate"):  # tolerant of a body cut off at the read limit
                body = zlib.decompressobj(31 if enc == "gzip" else 15).decompress(body)
            text = page_text(body.decode(r.headers.get_content_charset() or "utf-8", "replace")) if want_text else None
            return {"status": status, "final": final}, text
    except urllib.error.HTTPError as e:
        return {"status": e.code, "final": e.url}, None
    except Exception as e:
        return {"status": None, "error": type(e).__name__ + ": " + str(e)[:120]}, None

def klass(url, res):
    s = res.get("status")
    if s is None: return "nicht_erreichbar"
    if s in (404, 410): return "tot"
    if s in (401, 403, 429, 451): return "blockiert"
    if s >= 400: return "fehler"
    a, b = urllib.parse.urlparse(url), urllib.parse.urlparse(res.get("final") or url)
    if b.path in ("", "/") and a.path not in ("", "/"): return "startseite"
    return "ok"

# ---- what the current standings cite
st = db.query("""SELECT id, person, person.name AS name, sources, lr, ki, la, ip, ur
                 FROM (SELECT VALUE fn::current_standing(id) FROM person) WHERE $this != NONE;""")[0]
ids = {str(s["id"]): s for s in st}
stances = [x for x in db.query("SELECT standing, axis, source, quote, position FROM stance;")[0] if str(x["standing"]) in ids]
cites = collections.defaultdict(set)  # url -> standing ids
for s in st:
    for u in s.get("sources") or []: cites[u].add(str(s["id"]))
for x in stances:
    if x.get("source"): cites[x["source"]].add(str(x["standing"]))
quote_urls = {x["source"] for x in stances if x.get("quote") and x.get("source")}
urls = sorted(u for u in cites if re.match(r"https?://", u))

done = json.load(open(OUT)) if os.path.exists(OUT) else {}
todo = [u for u in urls if u not in done or done[u]["class"] in ("nicht_erreichbar", "fehler") or (u in quote_urls and not os.path.exists(os.path.join(CACHE, hashlib.sha1(u.encode()).hexdigest())))]
by_host = collections.defaultdict(list)
for u in todo: by_host[urllib.parse.urlparse(u).netloc].append(u)
lock = threading.Lock()
print(f"{len(urls)} Links, {len(todo)} zu holen, {len(by_host)} Hosts", flush=True)

def work(host):
    for u in by_host[host]:
        res, text = fetch(u, u in quote_urls)
        if res.get("status") is None and "Timeout" in res.get("error", "") + "timed out":
            time.sleep(5); res, text = fetch(u, u in quote_urls, timeout=60)
        res["class"] = klass(u, res)
        if text is not None:
            open(os.path.join(CACHE, hashlib.sha1(u.encode()).hexdigest()), "w").write(text)
        with lock:
            done[u] = res
            if len(done) % 200 == 0:
                json.dump(done, open(OUT, "w"), indent=0); print(len(done), flush=True)
        time.sleep(1.5)

with cf.ThreadPoolExecutor(24) as ex:
    list(ex.map(work, sorted(by_host, key=lambda h: -len(by_host[h]))))
json.dump(done, open(OUT, "w"), indent=0, sort_keys=True)

# ---- quotes
def quote_state(x):
    if re.search(r"youtube\.com|youtu\.be|podigee|spotify|x\.com|twitter\.com", x["source"]): return "Video, Ton oder Post"
    if x["source"].lower().split("?")[0].endswith(".pdf"): return "PDF"
    res = done.get(x["source"], {})
    path = os.path.join(CACHE, hashlib.sha1(x["source"].encode()).hexdigest())
    if res.get("class") != "ok" or not os.path.exists(path): return "Seite nicht lesbar"
    text, q = open(path).read(), norm(x["quote"]).strip(" .…")
    if q in text: return "gefunden"
    parts = [p.strip(" .,") for p in re.split(r"\.\.\.|…|\[…\]|\[\.\.\.\]", q) if len(p.split()) >= 2]
    if len(parts) > 1 and all(p in text for p in parts): return "gefunden"
    words = q.split()
    windows = [" ".join(words[i:i + 6]) for i in range(0, max(1, len(words) - 5))]
    hit = sum(w in text for w in windows)
    if windows and hit / len(windows) >= 0.5: return "teilweise"
    return "nicht gefunden"

qrows = [(x, quote_state(x)) for x in stances if x.get("quote") and x.get("source")]

# ---- report
C = collections.Counter(done[u]["class"] for u in urls if u in done)
dead = {"tot", "nicht_erreichbar", "startseite"}
per_standing = collections.defaultdict(list)
for u in urls:
    for sid in cites[u]: per_standing[sid].append(u)
only_dead = [ids[sid]["name"] for sid, us in per_standing.items() if us and all(done[u]["class"] in dead for u in us)]
only_wiki = [ids[sid]["name"] for sid, us in per_standing.items() if us and all("wikipedia.org" in u for u in us)]
rep = ["# Prüfung der Quellen (Dezember 2026)", "",
       f"Geprüft am {time.strftime('%Y-%m-%d')}: {len(urls)} verschiedene Links aus {len(st)} aktuellen Einordnungen "
       f"und {len(stances)} Positionen. Skript: [`check_sources.py`](check_sources.py), Rohdaten: [`links.json`](links.json).", "",
       "## Links", "", "| Ergebnis | Links |", "|---|---|"]
LABEL = {"ok": "erreichbar", "tot": "nicht mehr vorhanden (404/410)", "blockiert": "verweigert automatischen Abruf (401/403/429/451)",
         "fehler": "anderer Fehler", "nicht_erreichbar": "Server nicht erreichbar", "startseite": "auf Startseite umgeleitet"}
rep += [f"| {LABEL[k]} | {C[k]} |" for k in LABEL]
rep += ["", "„Verweigert“ heißt nicht tot: Viele Verlage sperren Skripte. Nur „nicht mehr vorhanden“, „nicht erreichbar“ und",
        "„auf Startseite umgeleitet“ gelten unten als tot.", "",
        f"## Einordnungen nur mit toten Links ({len(only_dead)})", "", ", ".join(sorted(only_dead)) or "keine", "",
        f"## Einordnungen nur mit Wikipedia-Links ({len(only_wiki)})", "", ", ".join(sorted(only_wiki)) or "keine", "",
        "## Zitate", "", "| Ergebnis | Zitate |", "|---|---|"]
QC = collections.Counter(s for _, s in qrows)
rep += [f"| {k} | {QC[k]} |" for k in ("gefunden", "teilweise", "nicht gefunden", "Seite nicht lesbar", "PDF",
                                          "Video, Ton oder Post")]
rep += ["", "Gefunden heißt: wörtlich im Seitentext (Anführungszeichen und Leerraum vereinheitlicht). Teilweise: mindestens",
        "die Hälfte der Sechs-Wort-Abschnitte. Nicht gefunden kann auch an einer Bezahlschranke, an nachgeladenem Text oder an",
        "einer Übersetzung liegen; die Fälle sind zur Durchsicht gelistet, nicht als Fehler belegt.", "",
        "### Nicht gefunden", ""]
rep += [f"- {ids[str(x['standing'])]['name']} ({x.get('axis') or '–'}): „{x['quote'][:140]}“ – {x['source']}"
        for x, s in qrows if s == "nicht gefunden"]
rep += ["", "## Tote Links je Person", ""]
dl = collections.defaultdict(list)
for u in urls:
    if done[u]["class"] in dead:
        for sid in cites[u]: dl[ids[sid]["name"]].append(f"{u} ({done[u].get('status') or done[u].get('error', '')[:40]})")
for n in sorted(dl): rep.append(f"- **{n}:** " + "; ".join(dl[n]))
open(os.path.join(HERE, "report.md"), "w").write("\n".join(rep) + "\n")
print(dict(C), dict(QC), f"nur tot: {len(only_dead)}, nur Wikipedia: {len(only_wiki)}")
