#!/usr/bin/env python3
"""One-off: turn six results of audit_blind_2.jsonl into a research file for round r6 (written to stdout).

Records are the current ones with a new `ip`, its reasoning, and the pages the auditors opened.
The README says why only these six were taken over.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

ADOPTED = {
    "hamed_abdel_samad",
    "gabor_steingart",
    "bodo_ramelow",
    "maxim_biller",
    "tucker_carlson",
    "annalena_baerbock",
}

for line in open(os.path.join(HERE, "audit_blind_2.jsonl"), encoding="utf-8"):
    a = json.loads(line)
    key = a["person"]
    if key not in ADOPTED:
        continue
    person, s = db.query(
        f"SELECT * FROM ONLY person:{key}; RETURN fn::current_standing(person:{key});"
    )
    stances = db.query(
        f"SELECT * FROM stance WHERE standing = {db.rid(s['id'])} ORDER BY id;"
    )[0]
    stances = [
        {
            k: x.get(k)
            for k in ("topic", "axis", "value", "position", "quote", "date", "source")
        }
        for x in stances
    ]
    for x in stances:
        if x["axis"] == "ip":
            # Positions recorded for the old value do not carry one with the opposite sign.
            keep = a["ip"] * a["bisher"] > 0
            x["axis"], x["value"] = ("ip", a["ip"]) if keep else (None, None)
    opened = (
        [p for p in a["positions"] if p["page_opened"]] if a["ip"] is not None else []
    )
    # Without an axis: single positions may point in different directions.
    stances += [
        {
            "topic": "israel_nahost",
            "axis": None,
            "value": None,
            "position": p["position"],
            "quote": None,
            "date": p["date"],
            "source": p["source"],
        }
        for p in opened
    ]
    value = "offen" if a["ip"] is None else f"{a['ip']:+.1f}".replace("-", "−")
    conf = f" (Konfidenz {a['confidence']})" if a["confidence"] else ""
    counter = (
        f" Einschränkend: {a['counter_evidence']}" if a["counter_evidence"] else ""
    )
    print(
        json.dumps(
            {
                "name": person["name"],
                "identity": person.get("identity"),
                "identity_uncertain": person.get("identity_uncertain", False),
                "affiliation": person.get("affiliation"),
                **{k: s.get(k) for k in ("lr", "ki", "la")},
                "ip": a["ip"],
                "confidence": s.get("confidence"),
                "evidence": (s.get("evidence") or "").rstrip()
                + f" ip {value}{conf}: {a['reasoning']}",
                "note": (
                    (s.get("note") or "").rstrip()
                    + f" Blind-Audit der Achse Israel/Palästina, 17.12.2026.{counter}"
                ).strip(),
                "verified": s.get("verified") or [],
                "sources": list(
                    dict.fromkeys(
                        [*(s.get("sources") or []), *(p["source"] for p in opened)]
                    )
                ),
                "stances": stances,
            },
            ensure_ascii=False,
        )
    )
