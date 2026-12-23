#!/usr/bin/env python3
"""Axis values from the pilot's answers, by the rules of FRAGENKATALOG.md, compared with the values now in the database.

Rules: contribution = answer × direction of the thesis; axis value = mean of the contributions, at least 3 answers;
confidence hoch from 6 answers with at least 2 of evidence level 1-2, mittel from 4, niedrig at 3.
lr: party value plus 0.7 × (ki − party ki) + 0.4 × (la − party la) for party members (party CHES values from
anchors.json), else 0.7 × ki + 0.4 × la; self-placement and Brandmauer answer shift it by at most ±0.3.
"""
import glob, json, os, statistics as S, sys
from collections import Counter, defaultdict
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

Q = json.load(open(os.path.join(HERE, "questions.json"), encoding="utf-8"))
ANCH = json.load(open(os.path.join(HERE, "..", "recalibration_2026-12-20", "anchors.json"), encoding="utf-8"))["parties"]
ALIAS = {"grüne": "Grüne", "bündnis 90/die grünen": "Grüne", "die grünen": "Grüne", "spd": "SPD", "cdu": "CDU",
         "csu": "CSU", "fdp": "FDP", "afd": "AfD", "bsw": "BSW", "bündnis sahra wagenknecht": "BSW",
         "die linke": "Die Linke", "linke": "Die Linke", "freie wähler": "Freie Wähler"}
GROUP = {p["name"]: p["group"] for p in json.load(open(os.path.join(HERE, "people.json"), encoding="utf-8"))}
AXES = ("ki", "la", "ur")
clip = lambda v: max(-2.0, min(2.0, v))  # noqa: E731
num = lambda a: isinstance(a, (int, float)) and not isinstance(a, bool)  # noqa: E731

def party_of(r):
    name = ((r.get("party") or {}).get("name") or "").lower()
    for k in sorted(ALIAS, key=len, reverse=True):
        if k in name:
            return ALIAS[k]
    return None

def score(r):
    out = {}
    by_axis = defaultdict(list)
    for a in r["answers"]:
        if num(a.get("answer")) and a["id"] in Q and not a["id"].startswith("lr"):
            d = 1 if Q[a["id"]]["yes"] == "+" else -1
            by_axis[a["id"][:2]].append((a["answer"] * d, a.get("level")))
    for ax in AXES:
        xs = by_axis[ax]
        strong = sum(1 for _, lv in xs if lv in (1, 2))
        out[ax] = round(S.mean(v for v, _ in xs), 1) if len(xs) >= 3 else None
        out[ax + "_n"] = len(xs)
        out[ax + "_conf"] = None if out[ax] is None else (
            "hoch" if len(xs) >= 6 and strong >= 2 else "mittel" if len(xs) >= 4 else "niedrig")
    p = party_of(r)
    ki, la = out["ki"], out["la"]
    if ki is not None and la is not None:
        if p:
            a = ANCH[p]
            lr = a["lr"] + 0.7 * (ki - a["ki"]) + 0.4 * (la - a["la"])
        else:
            lr = 0.7 * ki + 0.4 * la
        shifts = [x for x in ((r.get("self_placement") or {}).get("value"),
                              (r.get("brandmauer") or {}).get("answer")) if num(x)]
        if shifts:
            lr += max(-0.3, min(0.3, 0.15 * S.mean(shifts)))
        out["lr"] = round(clip(lr), 1)
    elif p:
        out["lr"] = ANCH[p]["lr"]  # party only: the party value, as the catalogue rule 1 says
    else:
        out["lr"] = None
    out["party"] = p
    return out

records = [json.loads(l) for f in sorted(glob.glob(os.path.join(HERE, "results", "batch_*.jsonl")))
           for l in open(f, encoding="utf-8") if l.strip()]
keys = db.person_keys(records)
cur = {k: db.query(f"RETURN fn::current_standing(person:{k});")[0] for k in keys}
rows = []
for k, r in zip(keys, records):
    s = score(r)
    rows.append({"name": r["name"], "group": GROUP.get(r["name"]), "pilot": s,
                 "r9": {ax: cur[k].get(ax) for ax in ("lr", "ki", "la", "ur")}, "searches": r.get("searches")})
json.dump(rows, open(os.path.join(HERE, "scores.json"), "w"), ensure_ascii=False, indent=1)

print(f"{len(rows)} Personen\n")
print("Werte je Person (Pilot / r9; n = beantwortete Thesen):")
for x in sorted(rows, key=lambda x: (x["group"] or "", x["name"])):
    p, o = x["pilot"], x["r9"]
    f = lambda v: "–" if v is None else f"{v:+.1f}"  # noqa: E731
    cells = "  ".join(f"{ax} {f(p.get(ax))}/{f(o.get(ax))}" + (f" n{p[ax + '_n']}" if ax != "lr" else "")
                      for ax in ("lr", "ki", "la", "ur"))
    print(f"  {x['group'] or '?':10} {x['name'][:24]:24} {cells}")
print()
for ax in ("lr", "ki", "la", "ur"):
    pairs = [(x["r9"][ax], x["pilot"][ax]) for x in rows if x["r9"][ax] is not None and x["pilot"][ax] is not None]
    only_r9 = sum(1 for x in rows if x["r9"][ax] is not None and x["pilot"][ax] is None)
    only_p = sum(1 for x in rows if x["r9"][ax] is None and x["pilot"][ax] is not None)
    if len(pairs) >= 3:
        a, b = zip(*pairs)
        d = [y - x for x, y in pairs]
        print(f"{ax}: beide {len(pairs)}, r {S.correlation(a, b):.2f}, Steigung {S.linear_regression(a, b).slope:.2f}, "
              f"mittl. Δ {S.mean(d):+.2f}, mittl. |Δ| {S.mean(map(abs, d)):.2f}, |Δ| ≥ 0,5: {sum(abs(v) >= 0.5 for v in d)}, "
              f"nur r9: {only_r9}, nur Pilot: {only_p}")
    else:
        print(f"{ax}: beide {len(pairs)}, nur r9: {only_r9}, nur Pilot: {only_p}")
print("\nBeantwortete Thesen je Gruppe (Mittel je Person):")
for g in ("Lücke", "dünn", "gut belegt"):
    xs = [x for x in rows if x["group"] == g]
    if xs:
        print(f"  {g:10} " + "  ".join(f"{ax} {S.mean(x['pilot'][ax + '_n'] for x in xs):.1f}" for ax in AXES)
              + f"  Suchen {S.mean(x['searches'] or 0 for x in xs):.0f}")
answered = Counter(a["id"] for r in records for a in r["answers"] if num(a.get("answer")))
levels = Counter(a.get("level") for r in records for a in r["answers"] if num(a.get("answer")))
print(f"\nBelegstufen der Antworten: {dict(sorted(levels.items(), key=lambda kv: str(kv[0])))}")
print("Antworten je These (von", len(records), "Personen):")
for q in Q:
    if not q.startswith("lr"):
        print(f"  {q} {answered[q]:2}  {Q[q]['thesis'][:80]}")
