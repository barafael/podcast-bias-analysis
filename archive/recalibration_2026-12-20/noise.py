#!/usr/bin/env python3
"""Second, independent re-placement of 40 people (results/sample_*.jsonl) vs. the main pass: how much does
re-placing from the same evidence vary?"""
import glob, json, os, statistics as S, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402
KNOWN = db.people_by_slug()

def load(pat):
    records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", pat))) for l in open(f) if l.strip()]
    return dict(zip(db.person_keys(records, KNOWN), records))
main, second = load("batch_*.jsonl"), load("sample_*.jsonl")
print(f"{len(second)} Personen doppelt eingeordnet")
for ax in ("lr", "ki", "la"):
    both = [(main[k][ax], g[ax]) for k, g in second.items() if main[k][ax] is not None and g[ax] is not None]
    one = sum((main[k][ax] is None) != (g[ax] is None) for k, g in second.items())
    d = [abs(a - b) for a, b in both]
    print(f"{ax}: beide {len(both)}, mittl. |Δ| {S.mean(d):.2f}, max {max(d):.1f}, ab 0,5: {sum(x >= 0.5 for x in d)}, "
          f"nur einer vergibt Wert: {one}")
