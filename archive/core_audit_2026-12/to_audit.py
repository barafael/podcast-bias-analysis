#!/usr/bin/env python3
"""Split the three-axis results into one file per axis in the format `db.py audit` reads (audit/lr.jsonl, …)."""
import glob, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl")))
           for l in open(f, encoding="utf-8") if l.strip()]
keys = db.person_keys(records)
# Since round r10 dropped lr, pull each person's pre-r10 lr value explicitly as `bisher`.
lr_r9 = {}
for s in db.query("SELECT person, lr FROM standing WHERE round != 'r10' ORDER BY assessed_at;")[0]:
    lr_r9[db.key_of(s["person"])] = s.get("lr")
os.makedirs(os.path.join(HERE, "audit"), exist_ok=True)
for ax in ("lr", "ki", "la"):
    with open(os.path.join(HERE, "audit", f"{ax}.jsonl"), "w", encoding="utf-8") as out:
        for k, r in zip(keys, records):
            row = {
                "name": r["name"], ax: r.get(ax), "confidence": (r.get("confidence") or {}).get(ax),
                "reasoning": (r.get("reasoning") or {}).get(ax) or "Keine eigene Positionierung gefunden.",
                "positions": [p for p in r.get("positions") or [] if p.get("axis") == ax],
                "counter_evidence": r.get("counter_evidence"),
            }
            if ax == "lr":
                row["bisher"] = lr_r9.get(k)
            out.write(json.dumps(row, ensure_ascii=False) + "\n")
print(f"{len(records)} Personen je Achse nach audit/ geschrieben")
