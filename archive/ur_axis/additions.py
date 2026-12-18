#!/usr/bin/env python3
"""One-off, December 2026: two positions found later, with a value each.

Tobias Huch had no recorded position on Ukraine/Russia, Torsten Heinrich none on Israel/Palestine. Each gets
one sourced position on his current standing and the value it supports. Runs once:
python3 archive/ur_axis/additions.py [DB], then python3 db.py export.
"""

import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

ADDITIONS = [
    {
        "person": "tobias_huch",
        "axis": "ur",
        "value": 1.0,
        "topic": "ukraine_russland",
        "date": "2022-03",
        "position": "Organisierte nach dem russischen Angriff 2022 mit der Liberalen Flüchtlingshilfe "
        "Medikamentenlieferungen (Antibiotika, Schmerzmittel, OP-Material) in die Ukraine und drängte "
        "öffentlich auf schnellere Ausfuhrgenehmigungen.",
        "quote": None,
        "source": "https://www.merkurist.de/mainz/gesellschaft/mainzer-tobias-huch-setzt-twitter-hilferuf-ab-karl-lauterbach-schaltet-sich-ein-art-3935",
    },
    {
        "person": "torsten_heinrich",
        "axis": "ip",
        "value": 1.0,
        "topic": "israel_nahost",
        "date": "2024-03",
        "position": "Weist den Genozid-Vorwurf gegen Israel im Gaza-Krieg zurück.",
        "quote": "Wenn Israel Genozid begehen wollte, dann gäbe es keine Palästinenser mehr.",
        "source": "https://x.com/Inclutus/status/1768644233282425055",
    },
]

stmts = []
for a in ADDITIONS:
    person = f"person:{a['person']}"
    sid = db.query(f"RETURN fn::current_standing({person}).id;")[0]
    standing = db.query(f"SELECT {a['axis']}, sources FROM {sid};")[0][0]
    if standing.get(a["axis"]) is not None:
        sys.exit(f"{a['person']}: {a['axis']} ist schon gesetzt.")
    n = len(db.query(f"SELECT VALUE id FROM stance WHERE standing = {sid};")[0])
    row = {
        "person": person,
        "standing": sid,
        "topic": a["topic"],
        "axis": a["axis"],
        "value": a["value"],
        "position": a["position"],
        "quote": a["quote"],
        "source": a["source"],
        "date": a["date"],
    }
    row = {k: v for k, v in row.items() if v is not None}
    content = json.dumps(row, ensure_ascii=False)
    for k in ("person", "standing"):
        content = content.replace(json.dumps(row[k]), row[k])
    stmts.append(
        f"CREATE stance:{a['person']}__{sid.split('__')[-1]}__{n + 1:02d} CONTENT {content};"
    )
    sources = standing["sources"] + [a["source"]]
    stmts.append(
        f"UPDATE {sid} SET {a['axis']} = {a['value']}, sources = {json.dumps(sources, ensure_ascii=False)};"
    )
db.transaction(stmts)
print(f"{len(stmts)} Änderungen. Danach: python3 db.py export")
