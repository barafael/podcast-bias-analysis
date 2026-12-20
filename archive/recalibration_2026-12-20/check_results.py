#!/usr/bin/env python3
"""Every result file parses, matches its batch person for person, and follows the output rules."""
import glob, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
bad, done = 0, 0
for b in sorted(glob.glob(os.path.join(HERE, "batches", "*.json"))):
    name = os.path.basename(b)[:-5]
    r = os.path.join(HERE, "results", name + ".jsonl")
    want = [p["person"] for p in json.load(open(b))]
    if not os.path.exists(r):
        print(f"{name}: fehlt"); continue
    try:
        got = [json.loads(l) for l in open(r) if l.strip()]
    except Exception as e:
        print(f"{name}: kein JSON ({e})"); bad += 1; continue
    keys = [g.get("person") for g in got]
    errs = []
    if keys != want:
        errs.append(f"Personen {sorted(set(want) ^ set(keys)) or 'Reihenfolge/doppelt'}")
    for g in got:
        vals = [g.get(a) for a in ("lr", "ki", "la")]
        if any(v is not None and not (-2 <= v <= 2) for v in vals): errs.append(f"{g['person']}: Wert außerhalb")
        if (all(v is None for v in vals)) != (g.get("confidence") is None): errs.append(f"{g['person']}: confidence")
        if g.get("confidence") not in (None, "hoch", "mittel", "niedrig"): errs.append(f"{g['person']}: confidence-Wert")
        for s in g.get("stance_values") or []:
            if s.get("axis") not in ("lr", "ki", "la") or not -2 <= s.get("value", 9) <= 2: errs.append(f"{g['person']}: stance {s}")
    if errs: bad += 1; print(name, "; ".join(errs))
    else: done += 1
print(f"in Ordnung: {done}, fehlerhaft: {bad}")
sys.exit(1 if bad else 0)
