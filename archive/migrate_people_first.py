"""One-off migration (December 2026): podcast-centred database `gaeste` -> people-centred `personen`.

Reads the old database, never writes to it. Ran before the raw research moved to archive/; the
paths below are where those files are now. `verified` was never imported before, so it comes from
the research files.

    python3 archive/migrate_people_first.py [--target personen]
"""

import argparse
import glob
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(HERE))
import db  # noqa: E402

PODCASTS = [
    (
        "ronzheimer",
        "RONZHEIMER.",
        ["Paul Ronzheimer", "Filipp Piatov"],
        "Der Politik-Podcast von Paul Ronzheimer und Filipp Piatov.",
    ),
    ("ungeskriptet", "{ungeskriptet}", ["Ben Berndt"], "Gespräche von Ben Berndt."),
    (
        "jungundnaiv",
        "Jung & Naiv",
        ["Tilo Jung"],
        "Politik für Desinteressierte, von Tilo Jung.",
    ),
]


def research():
    """Round-3 records by person; on overlap the first corpus won, as in the old importers."""
    out = {}
    for path in (
        *sorted(
            glob.glob(os.path.join(HERE, "research", "ronzheimer", "r3", "*.jsonl"))
        ),
        os.path.join(HERE, "research", "ungeskriptet", "guests_all.jsonl"),
        os.path.join(HERE, "research", "jungundnaiv", "guests_all.jsonl"),
    ):
        with open(path, encoding="utf-8") as f:
            for line in f:
                if line.strip():
                    r = json.loads(line)
                    out.setdefault(db.slug(r["name"]), r)
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--target", default="personen")
    ap.add_argument("--source", default="gaeste")
    args = ap.parse_args()
    old = {
        t: db.query(f"SELECT * FROM {t};", args.source)[0]
        for t in ("person", "episode", "appeared_in", "assessment", "stance")
    }
    raw = research()

    db.query(f"DEFINE DATABASE IF NOT EXISTS `{args.target}`;", args.source)
    db.DB_OVERRIDE = args.target
    if db.existing_rows():
        sys.exit(f"{args.target} ist nicht leer")
    db.apply_schema()

    stmts = []
    people = {p["id"] for p in old["person"]}
    for p in old["person"]:
        stmts.append(
            db.create(
                "person",
                {
                    k: p.get(k)
                    for k in (
                        "id",
                        "name",
                        "identity",
                        "identity_uncertain",
                        "affiliation",
                    )
                },
            )
        )
    for i, (key, name, hosts, description) in enumerate(PODCASTS, 1):
        stmts.append(
            db.create(
                "podcast",
                {
                    "id": f"podcast:{key}",
                    "name": name,
                    "position": i,
                    "description": description,
                },
            )
        )
        for host in hosts:
            pid = db.slug(host)
            if f"person:{pid}" not in people:
                stmts.append(db.create("person", {"id": f"person:{pid}", "name": host}))
            stmts.append(db.relation("hosts", pid, f"podcast:{key}"))
    for e in old["episode"]:
        stmts.append(db.create("episode", {**e, "podcast": f"podcast:{e['podcast']}"}))

    stances = {}
    for s in old["stance"]:
        stances.setdefault((s["person"], s["round"]), []).append(s)
    for a in old["assessment"]:
        key, round_ = db.key_of(a["person"]), a["round"].removeprefix("web_")
        verified = []
        if round_ == "r3":
            r = raw[key]
            if (r.get("evidence") or "") != (a.get("evidence") or ""):
                sys.exit(f"{key}: Recherche-Datei passt nicht zur Datenbank")
            verified = r["verified"]
        rows = sorted(
            stances.pop((a["person"], a["round"]), []),
            key=lambda s: (s["topic"], s.get("date") or "", s["position"]),
        )
        record = {**a, "verified": verified, "stances": rows}
        assessed_at = a["created_at"][:19] + "Z"
        stmts += [
            db.create(t, row)
            for t, row in db.standing_rows(key, round_, assessed_at, record)
        ]
    if stances:
        sys.exit(f"Stances ohne Einordnung: {list(stances)[:5]}")
    for e in old["appeared_in"]:
        stmts.append(db.relation("appeared_in", db.key_of(e["in"]), e["out"]))

    for k in range(0, len(stmts), 250):
        db.transaction(stmts[k : k + 250])

    # Every current standing must equal round 3 of the old database.
    new = {
        p["id"]: p["s"]
        for p in db.query("SELECT id, fn::current_standing(id) AS s FROM person;")[0]
    }
    for a in old["assessment"]:
        if a["round"] == "web_r3":
            s = new[a["person"]]
            for k in ("lr", "ki", "la", "confidence", "status"):
                if s.get(k) != a.get(k):
                    sys.exit(f"{a['person']}: {k} {a.get(k)!r} -> {s.get(k)!r}")
    print({t: len(db.query(f"SELECT VALUE id FROM {t};")[0]) for t in db.TABLES})
    print("Alle aktuellen Einordnungen stimmen mit dem alten Stand überein.")


if __name__ == "__main__":
    main()
