#!/usr/bin/env python3
"""Round r9: the re-scored core axes as a research file (written to stdout).

    python3 build_r9.py > r9.jsonl

Records are the current ones with the new lr/ki/la/confidence from results/batch_*.jsonl, corrected by
decisions.json where the review changed a value. ip and ur are left out, so they stay (db.py keep_optional).
Core-axis marks on positions come from the rater's stance_values; ip/ur marks stay as they were. The new
reasoning goes in front of the old evidence, which is kept and labelled as the reasoning before recalibration.
"""

import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

CORE = ("lr", "ki", "la")
DATE = "20.12.2026"
fmt = lambda v: "–" if v is None else f"{v:+.1f}".replace("-", "−").replace("+0.0", "0.0")

results = {}
for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl"))):
    for line in open(f, encoding="utf-8"):
        if line.strip():
            g = json.loads(line)
            results[g["person"]] = g
decisions = json.load(open(os.path.join(HERE, "decisions.json"), encoding="utf-8"))

for key in sorted(results):
    g = results[key]
    for ax, d in decisions.get(key, {}).items():
        if ax in CORE:
            g[ax] = d["value"]
            g["reasoning"][ax] = f"{g['reasoning'].get(ax, '')} Nach Durchsicht: {d['reason']}".strip()
        elif ax == "confidence":
            g["confidence"] = d["value"]
    if all(g[ax] is None for ax in CORE):
        g["confidence"] = None
    elif g.get("confidence") is None:
        sys.exit(f"{key}: Wert ohne confidence")

    person, s = db.query(f"SELECT * FROM ONLY person:{key}; RETURN fn::current_standing(person:{key});")
    stances = [
        {k: x.get(k) for k in ("topic", "axis", "value", "position", "quote", "date", "source")}
        for x in db.query(f"SELECT * FROM stance WHERE standing = {db.rid(s['id'])} ORDER BY id;")[0]
    ]
    marks = {sv["index"]: sv for sv in g.get("stance_values") or [] if sv.get("axis") in CORE}
    for i, x in enumerate(stances):
        if x["axis"] in ("ip", "ur"):
            continue
        sv = marks.get(i)
        x["axis"], x["value"] = (sv["axis"], round(float(sv["value"]), 1)) if sv else (None, None)

    old = {ax: s.get(ax) for ax in CORE}
    reasoning = " ".join(f"{ax} {fmt(g[ax])}: {g['reasoning'][ax].strip()}" for ax in CORE
                         if g[ax] is not None and g["reasoning"].get(ax))
    old_evidence = (s.get("evidence") or "").strip()
    evidence = reasoning
    if old_evidence:
        evidence += f"\n\nBegründung vor der Neukalibrierung (Werte dort nach alter Skala): {old_evidence}"
    changed = ", ".join(f"{ax} {fmt(old[ax])} → {fmt(g[ax])}" for ax in CORE if old[ax] != g[ax])
    note = (s.get("note") or "").rstrip()
    note += (f" Neu kalibriert an den Parteipositionen des Chapel Hill Expert Survey 2024 ({DATE}): "
             f"{changed or 'Werte unverändert'}.").replace("  ", " ")
    record = {
        "name": person["name"],
        "identity": person.get("identity"),
        "identity_uncertain": person.get("identity_uncertain", False),
        "affiliation": person.get("affiliation"),
        **{ax: g[ax] for ax in CORE},
        "confidence": g["confidence"],
        "evidence": evidence.strip() or old_evidence,
        "note": note.strip(),
        "verified": s.get("verified") or [],
        "sources": list(s.get("sources") or []),
        "stances": stances,
    }
    print(json.dumps(record, ensure_ascii=False))
