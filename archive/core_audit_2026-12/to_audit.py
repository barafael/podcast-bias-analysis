#!/usr/bin/env python3
"""Split the three-axis results into one file per axis in the format `db.py audit` reads (audit/lr.jsonl, …)."""
import glob, json, os
HERE = os.path.dirname(os.path.abspath(__file__))
records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl")))
           for l in open(f, encoding="utf-8") if l.strip()]
os.makedirs(os.path.join(HERE, "audit"), exist_ok=True)
for ax in ("lr", "ki", "la"):
    with open(os.path.join(HERE, "audit", f"{ax}.jsonl"), "w", encoding="utf-8") as out:
        for r in records:
            out.write(json.dumps({
                "name": r["name"], ax: r.get(ax), "confidence": (r.get("confidence") or {}).get(ax),
                "reasoning": (r.get("reasoning") or {}).get(ax) or "Keine eigene Positionierung gefunden.",
                "positions": [p for p in r.get("positions") or [] if p.get("axis") == ax],
                "counter_evidence": r.get("counter_evidence"),
            }, ensure_ascii=False) + "\n")
print(f"{len(records)} Personen je Achse nach audit/ geschrieben")
