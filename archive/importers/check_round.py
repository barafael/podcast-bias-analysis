#!/usr/bin/env python3
"""Validates JSONL files for a research round or for {ungeskriptet} / Jung & Naiv.

    python3 archive/importers/check_round.py r2   # Ronzheimer round 2: integer axes -2 .. +2
    python3 archive/importers/check_round.py r3   # Ronzheimer round 3: float axes -2.0 .. +2.0
    python3 archive/importers/check_round.py ug   # {ungeskriptet}: float axes -2.0 .. +2.0
    python3 archive/importers/check_round.py jn   # Jung & Naiv: float axes -2.0 .. +2.0

Exit 1 on missing files, structural errors, expired redirect links, or duplicate sources.
"""

import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RESEARCH = os.path.join(os.path.dirname(HERE), "research")
RONZHEIMER = os.path.join(RESEARCH, "ronzheimer")
if len(sys.argv) != 2 or sys.argv[1] not in ("r2", "r3", "ug", "jn"):
    sys.exit("Usage: python3 archive/importers/check_round.py r2|r3|ug|jn")
RN = sys.argv[1]
FLOAT = RN != "r2"
TOPICS = {
    "ukraine_russland",
    "usa_trump",
    "nato_bundeswehr",
    "israel_nahost",
    "china",
    "eu_integration",
    "migration",
    "innere_sicherheit",
    "buergerrechte",
    "sozialstaat",
    "steuern_finanzen",
    "wirtschaft_markt",
    "klima_energie",
    "gesellschaft_identitaet",
    "afd_brandmauer",
    "sonstiges",
}
AXES = ("lr", "ki", "la")
CONF = {"hoch", "mittel", "niedrig", None}
errors = []
warnings = []
totals = {
    "people": 0,
    "with_axis": 0,
    "all3": 0,
    "stances": 0,
    "axis_stances": 0,
    "by_axis": {a: 0 for a in AXES},
}
batch_stats = []


def is_axis(v):
    types = (int, float) if FLOAT else int
    return v is None or (
        isinstance(v, types) and not isinstance(v, bool) and -2.0 <= float(v) <= 2.0
    )


def url(v):
    return (
        isinstance(v, str)
        and v.startswith(("http://", "https://"))
        and "vertexaisearch.cloud.google.com" not in v
    )


if RN == "ug":
    ug_inp = json.load(
        open(
            os.path.join(RESEARCH, "ungeskriptet", "guests_input.json"),
            encoding="utf-8",
        )
    )
    file_specs = [
        (
            "ug",
            os.path.join(RESEARCH, "ungeskriptet", "guests_all.jsonl"),
            [g["name"] for g in ug_inp["guests"]],
        )
    ]
elif RN == "jn":
    jn_inp = json.load(
        open(
            os.path.join(RESEARCH, "jungundnaiv", "guests_input.json"), encoding="utf-8"
        )
    )
    file_specs = [
        (
            "jn",
            os.path.join(RESEARCH, "jungundnaiv", "guests_all.jsonl"),
            [g["name"] for g in jn_inp["guests"]],
        )
    ]
else:
    file_specs = []
    for path in sorted(glob.glob(os.path.join(RONZHEIMER, RN, f"batch_*_{RN}.jsonl"))):
        batch = os.path.basename(path).split("_")[1]
        inp = os.path.join(RONZHEIMER, f"batch_{batch}.jsonl")
        exp = [
            json.loads(line)["name"]
            for line in open(inp, encoding="utf-8")
            if line.strip()
        ]
        file_specs.append((batch, path, exp))

if not file_specs:
    sys.exit(f"No research files found for {RN} under {RESEARCH}")

for batch, path, expected in file_specs:
    got = []
    stats = {
        "batch": batch,
        "people": 0,
        "with_axis": 0,
        "stances": 0,
        "axis_stances": 0,
        "by_axis": {a: 0 for a in AXES},
    }
    with open(path, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if not line.strip():
                errors.append(f"{batch}:{n}: empty line")
                continue
            try:
                r = json.loads(line)
            except Exception as e:
                errors.append(f"{batch}:{n}: invalid JSON ({e})")
                continue
            got.append(r.get("name"))
            stats["people"] += 1
            totals["people"] += 1
            for key in (
                "name",
                "identity",
                "affiliation",
                "confidence",
                "evidence",
                "note",
                "verified",
                "sources",
                "stances",
            ):
                if key not in r:
                    errors.append(f"{batch}:{n} {r.get('name')}: missing field {key}")
            if r.get("confidence") not in CONF:
                errors.append(
                    f"{batch}:{n} {r.get('name')}: confidence={r.get('confidence')!r}"
                )
            if not isinstance(r.get("sources"), list) or any(
                not url(s) for s in r.get("sources") or []
            ):
                errors.append(
                    f"{batch}:{n} {r.get('name')}: sources must be canonical http(s) URLs"
                )
            sources = r.get("sources") or []
            if len(sources) != len(set(sources)):
                errors.append(f"{batch}:{n} {r.get('name')}: duplicate URL in sources")
            vals = {}
            for a in AXES:
                v = r.get(a)
                if not is_axis(v):
                    errors.append(f"{batch}:{n} {r.get('name')}: invalid {a}={v!r}")
                vals[a] = v
            nvals = sum(v is not None for v in vals.values())
            if nvals:
                stats["with_axis"] += 1
                totals["with_axis"] += 1
            if nvals == 3:
                totals["all3"] += 1
            if FLOAT and nvals == 0 and r.get("confidence") is not None:
                errors.append(
                    f"{batch}:{n} {r.get('name')}: n.e. but confidence={r.get('confidence')!r}"
                )
            for a, v in vals.items():
                if v is not None:
                    stats["by_axis"][a] += 1
                    totals["by_axis"][a] += 1
                    if not sources:
                        errors.append(
                            f"{batch}:{n} {r.get('name')}: {a} set but no source"
                        )
                    if not (r.get("evidence") or "").strip():
                        errors.append(
                            f"{batch}:{n} {r.get('name')}: {a} set but evidence is empty"
                        )
            if not FLOAT and not (r.get("note") or "").strip() and nvals == 0:
                warnings.append(f"{batch}:{n} {r.get('name')}: n.e. without note")
            stances = r.get("stances")
            if not isinstance(stances, list):
                errors.append(f"{batch}:{n} {r.get('name')}: stances is not a list")
                stances = []
            for j, s in enumerate(stances, 1):
                stats["stances"] += 1
                totals["stances"] += 1
                if not isinstance(s, dict):
                    errors.append(
                        f"{batch}:{n} {r.get('name')} stance {j}: kein Objekt"
                    )
                    continue
                if s.get("topic") not in TOPICS:
                    errors.append(
                        f"{batch}:{n} {r.get('name')} stance {j}: topic={s.get('topic')!r}"
                    )
                if not (s.get("position") or "").strip():
                    errors.append(
                        f"{batch}:{n} {r.get('name')} stance {j}: position fehlt"
                    )
                if s.get("axis") is not None and s.get("axis") not in AXES:
                    errors.append(
                        f"{batch}:{n} {r.get('name')} stance {j}: axis={s.get('axis')!r}"
                    )
                if s.get("axis") is not None:
                    stats["axis_stances"] += 1
                    totals["axis_stances"] += 1
                    if not is_axis(s.get("value")) or s.get("value") is None:
                        errors.append(
                            f"{batch}:{n} {r.get('name')} stance {j}: axis ohne gültigen Wert"
                        )
                elif s.get("value") is not None:
                    warnings.append(
                        f"{batch}:{n} {r.get('name')} stance {j}: value ohne axis"
                    )
                if s.get("source") is not None:
                    if not url(s.get("source")):
                        errors.append(
                            f"{batch}:{n} {r.get('name')} stance {j}: source keine kanonische URL"
                        )
                    elif FLOAT and s.get("source") not in sources:
                        errors.append(
                            f"{batch}:{n} {r.get('name')} stance {j}: source fehlt in person.sources"
                        )
    if got != expected:
        missing = [x for x in expected if x not in got]
        extra = [x for x in got if x not in expected]
        if missing:
            errors.append(f"{batch}: fehlende Personen: {missing}")
        if extra:
            errors.append(f"{batch}: unbekannte Personen: {extra}")
        if not missing and not extra:
            errors.append(f"{batch}: Reihenfolge weicht von der Eingabe ab")
    batch_stats.append(stats)

for s in batch_stats:
    print(
        f"Batch {s['batch']}: {s['people']:3d} Personen, {s['with_axis']:3d} mit Achse, "
        f"{s['stances']:3d} Stances ({s['axis_stances']} mit Achse), Achsen {s['by_axis']}"
    )
print(
    f"Gesamt: {totals['people']} Personen, {totals['with_axis']} mit mindestens einer Achse "
    f"({totals['all3']} mit allen 3), {totals['stances']} Stances ({totals['axis_stances']} mit Achse), "
    f"Achsen {totals['by_axis']}"
)
if warnings:
    print(f"\n{len(set(warnings))} Warnungen (erste 20):")
    for w in sorted(set(warnings))[:20]:
        print("  !", w)
if errors:
    print(f"\n{len(errors)} Fehler:")
    for e in errors[:80]:
        print("  X", e)
    sys.exit(1)
print("\nStructure OK.")
