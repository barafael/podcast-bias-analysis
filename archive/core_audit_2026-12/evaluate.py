#!/usr/bin/env python3
"""Agreement of the audit with the values now in the database, per axis; cases with |Δ| ≥ 0.5 for review."""
import glob, json, os, statistics as S, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl")))
           for l in open(f, encoding="utf-8") if l.strip()]
keys = db.person_keys(records)
cur = {db.key_of(s["person"]): s for s in db.query(
    "SELECT person, lr, ki, la, round FROM (SELECT VALUE fn::current_standing(id) FROM person) WHERE $this != NONE;")[0]}
for s in db.query("SELECT person, lr FROM standing WHERE round != 'r10' ORDER BY assessed_at;")[0]:
    k = db.key_of(s["person"])
    if k in cur and cur[k].get("round") == "r10":
        cur[k]["lr"] = s.get("lr")
jn = set(json.load(open(os.path.join(HERE, "people.json"), encoding="utf-8"))["jungundnaiv"])
flags = []
print(f"{len(records)} Personen geprüft")
for ax in ("lr", "ki", "la"):
    for label, pick in (("alle", lambda r: True), ("Jung & Naiv", lambda r: r["name"] in jn)):
        pairs = [(cur[k][ax], r[ax], r) for k, r in zip(keys, records)
                 if pick(r) and cur.get(k, {}).get(ax) is not None and r.get(ax) is not None]
        only_db = sum(1 for k, r in zip(keys, records) if pick(r) and cur.get(k, {}).get(ax) is not None and r.get(ax) is None)
        only_au = sum(1 for k, r in zip(keys, records) if pick(r) and cur.get(k, {}).get(ax) is None and r.get(ax) is not None)
        if len(pairs) < 3:
            print(f"{ax} {label}: zu wenige Paare ({len(pairs)})"); continue
        a, b = [p[0] for p in pairs], [p[1] for p in pairs]
        d = [y - x for x, y in zip(a, b)]
        sign = sum(1 for x, y in zip(a, b) if x * y < 0 and abs(x) >= 0.3 and abs(y) >= 0.3)
        print(f"{ax} {label}: beide {len(pairs)}, r {S.correlation(a, b):.2f}, mittl. Δ {S.mean(d):+.2f}, "
              f"mittl. |Δ| {S.mean(map(abs, d)):.2f}, |Δ| ≥ 0,5: {sum(round(abs(x), 2) >= 0.5 for x in d)}, "
              f"Vorzeichen gekippt: {sign}, nur Datenbank: {only_db}, nur Prüfung: {only_au}")
    for k, r in zip(keys, records):
        x, y = cur.get(k, {}).get(ax), r.get(ax)
        if x is not None and y is not None and round(abs(y - x), 2) >= 0.5:
            flags.append({"name": r["name"], "axis": ax, "db": x, "audit": y, "confidence": r["confidence"][ax],
                          "reasoning": r["reasoning"][ax]})
json.dump(flags, open(os.path.join(HERE, "flags.json"), "w"), ensure_ascii=False, indent=1)
print(f"{len(flags)} Abweichungen ab 0,5 in flags.json")
