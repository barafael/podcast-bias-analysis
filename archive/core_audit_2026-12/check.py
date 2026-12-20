#!/usr/bin/env python3
"""Every result file parses, has each person of its batch exactly once, and follows the output format."""
import glob, json, os, re
HERE = os.path.dirname(os.path.abspath(__file__))
AX = ("lr", "ki", "la")
CONF = {"hoch", "mittel", "niedrig"}
ok = bad = 0
for b in sorted(glob.glob(os.path.join(HERE, "batches", "batch_*.json"))):
    want = [p["name"] for p in json.load(open(b, encoding="utf-8"))]
    f = os.path.join(HERE, "results", os.path.basename(b).replace(".json", ".jsonl"))
    errs = []
    if not os.path.exists(f):
        print(f"{os.path.basename(f)}: fehlt"); bad += 1; continue
    got = []
    for n, line in enumerate(open(f, encoding="utf-8"), 1):
        if line.strip():
            try: got.append(json.loads(line))
            except json.JSONDecodeError as e: errs.append(f"Zeile {n}: {e}")
    names = [g.get("name") for g in got]
    if sorted(names) != sorted(want):
        errs.append(f"fehlt {sorted(set(want) - set(names))}, zu viel {sorted(set(names) - set(want))}, "
                    f"doppelt {sorted({x for x in names if names.count(x) > 1})}")
    for g in got:
        who = g.get("name")
        conf, reas = g.get("confidence") or {}, g.get("reasoning") or {}
        for ax in AX:
            v = g.get(ax)
            if v is not None and not (isinstance(v, (int, float)) and -2 <= v <= 2):
                errs.append(f"{who}: {ax} = {v!r}")
            if (v is None) != (conf.get(ax) is None) or (conf.get(ax) is not None and conf[ax] not in CONF):
                errs.append(f"{who}: confidence {ax} = {conf.get(ax)!r} bei Wert {v!r}")
            if v is not None and not reas.get(ax):
                errs.append(f"{who}: reasoning {ax} fehlt")
            if v is not None and not any(p.get("axis") == ax for p in g.get("positions") or []):
                errs.append(f"{who}: keine Position für {ax}")
        for p in g.get("positions") or []:
            if p.get("axis") not in AX or p.get("direction") not in ("+", "-", "0") \
               or not re.match(r"https?://", p.get("source") or ""):
                errs.append(f"{who}: Position {json.dumps(p, ensure_ascii=False)[:120]}")
    if errs:
        bad += 1; print(f"{os.path.basename(f)}:"); [print("  " + e) for e in errs]
    else:
        ok += 1
print(f"in Ordnung: {ok}, fehlerhaft oder fehlend: {bad}")
