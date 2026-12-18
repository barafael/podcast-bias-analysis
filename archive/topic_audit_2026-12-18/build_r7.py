#!/usr/bin/env python3
"""The values an audit took over, as a research file for a new round (written to stdout).

    python3 build_r7.py              # this folder: round r7
    python3 build_r7.py nachpruefung # the careful re-check of the nulls: round r8

Records are the current ones with the new `ur` or `ip`, the auditors' reasoning, and the pages they opened as positions
without an axis value. decisions.json lists who was taken over; the README says why.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

TOPIC = {"ur": "ukraine_russland", "ip": "israel_nahost"}
NAME = {"ur": "Ukraine/Russland", "ip": "Israel/Palästina"}

DIR = os.path.join(HERE, sys.argv[1]) if len(sys.argv) > 1 else HERE
decisions = json.load(open(os.path.join(DIR, "decisions.json"), encoding="utf-8"))
audits = {
    (axis, a["person"]): a
    for axis in TOPIC
    if os.path.exists(os.path.join(DIR, f"{axis}_results.jsonl"))
    for a in map(
        json.loads, open(os.path.join(DIR, f"{axis}_results.jsonl"), encoding="utf-8")
    )
}
people = sorted({k for axis in TOPIC for k in decisions[axis]["adopted"]})

for key in people:
    person, s = db.query(
        f"SELECT * FROM ONLY person:{key}; RETURN fn::current_standing(person:{key});"
    )
    stances = [
        {
            k: x.get(k)
            for k in ("topic", "axis", "value", "position", "quote", "date", "source")
        }
        for x in db.query(
            f"SELECT * FROM stance WHERE standing = {db.rid(s['id'])} ORDER BY id;"
        )[0]
    ]
    record = {
        "name": person["name"],
        "identity": person.get("identity"),
        "identity_uncertain": person.get("identity_uncertain", False),
        "affiliation": person.get("affiliation"),
        **{k: s.get(k) for k in ("lr", "ki", "la", "ip", "ur", "confidence")},
        "evidence": (s.get("evidence") or "").rstrip(),
        "note": (s.get("note") or "").rstrip(),
        "verified": s.get("verified") or [],
        "sources": list(s.get("sources") or []),
    }
    for axis in TOPIC:
        if key not in decisions[axis]["adopted"]:
            continue
        a = audits[axis, key]
        new, old = a[axis], s.get(axis)
        for x in stances:
            if x["axis"] == axis:
                # Positions recorded for the old value keep it only where the sign agrees.
                x["value"] = new if new * old > 0 else None
                x["axis"] = axis if new * old > 0 else None
        opened = [
            p
            for p in a["positions"]
            if p.get("page_opened") and db.is_url(p.get("source") or "")
        ]
        stances += [
            {
                "topic": TOPIC[axis],
                "axis": None,
                "value": None,
                "position": p["position"],
                "quote": None,
                "date": p.get("date"),
                "source": p["source"],
            }
            for p in opened
        ]
        record[axis] = new
        value = f"{new:+.1f}".replace("-", "−")
        record["evidence"] += (
            f" {axis} {value} (Konfidenz {a['confidence']}): {a['reasoning']}"
        )
        counter = (
            f" Einschränkend: {a['counter_evidence']}"
            if a.get("counter_evidence")
            else ""
        )
        record["note"] += (
            f" Blind-Audit {NAME[axis]}, 18.12.2026: bisher {old:+.1f}.{counter}"
        )
        record["sources"] = list(
            dict.fromkeys([*record["sources"], *(p["source"] for p in opened)])
        )
    record["note"] = record["note"].strip()
    record["evidence"] = record["evidence"].strip()
    record["stances"] = stances
    print(json.dumps(record, ensure_ascii=False))
