"""Builds round r10: the current standing of every researched person, with hd added and lr dropped.

    python3 archive/hd_axis/build_r10.py [--db NAME] > archive/hd_axis/r10.jsonl

Sources: pilot/results_{A,B}_*.jsonl (two passes; items are averaged) and round/results_*.jsonl (one pass).
hd = mean of the items with a value, at least two, to one decimal. Each hd item becomes a stance with
topic nato_bundeswehr, axis hd and its item; lr is not carried over, and stances that were marked for lr
lose the mark (the position stays). Everyone whose current standing has a value keeps it; ip and ur are
written explicitly so they stay as they are.
"""

import glob, json, os, re, statistics as S, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
ITEMS = ["spending", "service", "arms", "deterrence", "deployment"]
CONF_ORDER = {"niedrig": 0, "mittel": 1, "hoch": 2}


def db(sql, args):
    cmd = [sys.executable, os.path.join(args.root, "db.py")] + (["--db", args.db] if args.db else []) + ["query", sql]
    return json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)


def url_ok(u):
    return isinstance(u, str) and re.match(r"https?://\S+$", u) and "vertexaisearch" not in u


def research():
    """person key -> list of result records (one per pass)."""
    out = {}
    paths = glob.glob(os.path.join(HERE, "pilot", "results_*.jsonl")) + glob.glob(os.path.join(HERE, "round", "results_*.jsonl"))
    for p in sorted(paths):
        for line in open(p, encoding="utf-8"):
            if line.strip():
                r = json.loads(line)
                out.setdefault(r["person"], []).append(r)
    return out


def combine(passes):
    items = {}
    for i in ITEMS:
        v = [r["items"].get(i) for r in passes if r["items"].get(i) is not None]
        items[i] = round(S.mean(v), 2) if v else None
    known = [v for v in items.values() if v is not None]
    hd = round(S.mean(known), 1) if len(known) >= 2 else None
    if hd == 0:
        hd = 0.0
    confs = [r["confidence"] for r in passes if r.get("confidence")]
    conf = min(confs, key=CONF_ORDER.get) if confs else None
    return items, hd, conf


def main():
    import argparse

    ap = argparse.ArgumentParser()
    ap.add_argument("--db")
    ap.add_argument("--root", default=ROOT, help="Verzeichnis mit db.py")
    args = ap.parse_args()
    rows = db(
        "SELECT record::id(id) AS key, name, identity, identity_uncertain, affiliation, fn::current_standing(id) AS s, "
        "(SELECT topic, axis, value, position, quote, date, source FROM stance WHERE standing = fn::current_standing($parent.id).id) AS st "
        "FROM person WHERE fn::current_standing(id) != NONE;",
        args,
    )[0]
    res = research()
    missing = set(res) - {r["key"] for r in rows}
    if missing:
        sys.exit(f"Ergebnisse ohne bestehende Einordnung: {sorted(missing)}")
    stats = {"mit hd": 0, "ohne hd": 0, "nicht recherchiert": 0}
    for row in sorted(rows, key=lambda r: r["key"]):
        s = row["s"]
        passes = res.get(row["key"])
        if not passes:
            stats["nicht recherchiert"] += 1
            continue
        items, hd, hd_conf = combine(passes)
        stats["mit hd" if hd is not None else "ohne hd"] += 1
        stances = []
        for st in row["st"] or []:
            st = {k: v for k, v in st.items() if v is not None}
            if st.get("axis") == "lr":
                st.pop("axis"), st.pop("value", None)
            stances.append({"quote": None, "date": None, "source": None, "axis": None, "value": None, **st})
        sources = list(s.get("sources") or [])
        if hd is not None:
            seen = set()
            for r in passes:
                for p in r.get("positions") or []:
                    i = p.get("item")
                    if i not in ITEMS or items.get(i) is None or p.get("value") is None or not url_ok(p.get("source")):
                        continue
                    if (i, p["source"]) in seen:
                        continue
                    seen.add((i, p["source"]))
                    if p["source"] not in sources:
                        sources.append(p["source"])
                    stances.append({
                        "topic": "nato_bundeswehr", "axis": "hd", "item": i,
                        "value": max(-2.0, min(2.0, float(p["value"]))),
                        "position": p["position"], "quote": None,
                        "date": str(p["date"]) if p.get("date") else None, "source": p["source"],
                    })
        core = any(s.get(a) is not None for a in ("ki", "la")) or hd is not None
        conf = s.get("confidence") if any(s.get(a) is not None for a in ("ki", "la")) else hd_conf
        reasoning = " ".join(r["reasoning"] for r in passes if r.get("reasoning") and hd is not None)
        evidence = (s.get("evidence") or "").strip()
        if reasoning:
            evidence = (evidence + "\n\n" if evidence else "") + "Taube–Falke: " + reasoning
        print(json.dumps({
            "name": row["name"], "identity": row.get("identity"), "identity_uncertain": bool(row.get("identity_uncertain")),
            "affiliation": row.get("affiliation"),
            "ki": s.get("ki"), "la": s.get("la"), "hd": hd, "ip": s.get("ip"), "ur": s.get("ur"),
            "confidence": conf if core else None,
            "evidence": evidence, "note": s.get("note") or "", "verified": s.get("verified") or [],
            "sources": sources, "stances": stances,
        }, ensure_ascii=False))
    print(json.dumps(stats, ensure_ascii=False), file=sys.stderr)


main()
