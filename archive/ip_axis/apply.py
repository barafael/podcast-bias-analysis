#!/usr/bin/env python3
"""One-off: add the optional axis `ip` to the current standings, from values.jsonl.

Only the current standing gets a value; rounds r1 and r2 never assessed this axis. `marked` lists the
positions that carry the value as their axis. Nothing else changes. Runs once: python3 archive/ip_axis/apply.py [DB]
"""

import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
sys.path.insert(0, ROOT)
import db  # noqa: E402

if len(sys.argv) > 1:
    db.DB_OVERRIDE = sys.argv[1]
if db.query("SELECT VALUE id FROM standing WHERE ip != NONE LIMIT 1;")[0]:
    sys.exit("ip ist schon gesetzt.")

with open(os.path.join(ROOT, "schema.surql"), encoding="utf-8") as f:
    schema = f.read()
fields = re.findall(
    r"DEFINE FIELD IF NOT EXISTS (?:ip +ON standing|axis +ON stance) .*?;\n",
    schema,
    re.S,
)
assert len(fields) == 2
stmts = [s.replace("IF NOT EXISTS", "OVERWRITE") for s in fields]

current = {
    db.key_of(s["person"]): s["id"]
    for s in db.query(
        "SELECT id, person, assessed_at FROM standing ORDER BY assessed_at;"
    )[0]
}
stances = {
    (s["standing"], s["position"]): s
    for s in db.query("SELECT id, standing, position, axis FROM stance;")[0]
}
with open(os.path.join(HERE, "values.jsonl"), encoding="utf-8") as f:
    for line in f:
        r = json.loads(line)
        sid = current[r["person"]]
        stmts.append(f"UPDATE {db.rid(sid)} SET ip = {float(r['ip'])};")
        for position in r["marked"]:
            s = stances[sid, position]
            assert s.get("axis") is None, s
            stmts.append(
                f"UPDATE {db.rid(s['id'])} SET axis = 'ip', value = {float(r['ip'])};"
            )
db.transaction(stmts)
print(f"{len(stmts) - 2} Änderungen. Danach: python3 db.py export")
