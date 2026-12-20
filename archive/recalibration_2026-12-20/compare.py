#!/usr/bin/env python3
"""New (r9 results) vs. old (current standing) per axis: shift, slope, lost and new values, flagged cases."""
import glob, json, os, statistics as S, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402
old = {r["id"].split(":")[1].rsplit("__", 1)[0]: r for r in json.load(open(os.path.join(HERE, "..", "validation_2026-12-19", "current.json")))[-1]}
records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl"))) for l in open(f) if l.strip()]
new = dict(zip(db.person_keys(records), records))
print(f"{len(new)} Personen neu eingeordnet")
flags = []
for ax in ("lr", "ki", "la"):
    pairs = [(old[k][ax], g[ax]) for k, g in new.items() if old[k][ax] is not None and g[ax] is not None]
    lost = [k for k, g in new.items() if old[k][ax] is not None and g[ax] is None]
    gained = [k for k, g in new.items() if old[k][ax] is None and g[ax] is not None]
    o, n = zip(*pairs)
    d = [b - a for a, b in pairs]
    print(f"{ax}: beide {len(pairs)}, r {S.correlation(o, n):.2f}, Steigung neu~alt {S.linear_regression(o, n).slope:.2f}, "
          f"mittl. Δ {S.mean(d):+.2f}, mittl. |Δ| {S.mean(map(abs, d)):.2f}, SD alt {S.pstdev(o):.2f} neu {S.pstdev(n):.2f}, "
          f"verloren {len(lost)}, neu {len(gained)}")
    for k, g in new.items():
        a, b = old[k][ax], g[ax]
        if a is not None and b is not None and (abs(b - a) >= 0.8 or (a * b < 0 and abs(b - a) >= 0.3)):
            flags.append((g["name"], ax, a, b, "Δ"))
        if a is not None and b is None: flags.append((g["name"], ax, a, None, "verloren"))
if "-v" in sys.argv:
    for f in sorted(flags, key=lambda x: (x[4], x[1], x[0])): print(*f, sep=" | ")
json.dump(flags, open(os.path.join(HERE, "flags.json"), "w"), ensure_ascii=False, indent=0)
