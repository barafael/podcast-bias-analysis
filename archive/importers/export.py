#!/usr/bin/env python3
"""Export the corpus for the browser map: crates/rzapp/public/data/.

Reads the running SurrealDB (db/ronzheimer.db, container ronzheimer-surrealdb) over HTTP and
writes SurrealQL files that the web worker loads on page load:

    schema.surql            schema from ../schema.surql (guest SELECT permissions only)
    data/person.surql       people (all podcasts)
    data/episode.surql      episodes (podcast field: ronzheimer | ungeskriptet | jungundnaiv)
    data/appeared_in.surql  appearances
    data/assessment.surql   assessments (rounds 1-3)
    data/stance.surql       sourced stances
    manifest.json           load order, sizes, content version

Also writes the three eagerly loaded bundles for map and dossiers (one per podcast, current round web_r3):

    viewer.json             RONZHEIMER.
    ungeskriptet.json       {ungeskriptet}
    jungundnaiv.json        Jung & Naiv

    python3 web/export.py            # write dataset
    python3 web/export.py --check    # exit 1 if dataset is stale
"""

import hashlib
import json
import os
import shutil
import sys

WEB = os.path.dirname(os.path.abspath(__file__))
CORPUS = os.path.dirname(WEB)
OUT = os.path.join(WEB, "crates", "rzapp", "public", "data")
sys.path.insert(0, CORPUS)

import sdb  # noqa: E402

DATETIME_FIELDS = {
    ("episode", "date"),
    ("person", "updated_at"),
    ("assessment", "created_at"),
}
LINK_FIELDS = {"person", "in", "out"}

TABLES = [
    ("person", "data/person.surql"),
    ("episode", "data/episode.surql"),
    ("appeared_in", "data/appeared_in.surql"),
    ("assessment", "data/assessment.surql"),
    ("stance", "data/stance.surql"),
]


def query(sql):
    return sdb.query(sql)[0]


def rid(value):
    """'person:ahmad_mansour' -> person:`ahmad_mansour` (safe as a record ID)."""
    table, key = value.split(":", 1)
    key = key.strip("`")
    return f"{table}:`{key}`"


def value_literal(table, key, value):
    if (table, key) in DATETIME_FIELDS and isinstance(value, str):
        return f"d{json.dumps(value, ensure_ascii=False)}"
    if key in LINK_FIELDS and isinstance(value, str):
        return rid(value)
    return json.dumps(value, ensure_ascii=False)


def rows_to_surql(table):
    rows = query(f"SELECT * FROM {table};")
    lines = []
    for row in sorted(rows, key=lambda r: r["id"]):
        parts = []
        for key in sorted(row):
            if key == "id" or row[key] is None:
                continue
            parts.append(
                f"{json.dumps(key, ensure_ascii=False)}: {value_literal(table, key, row[key])}"
            )
        if "in" in row and "out" in row:
            # Relations must be created with RELATE; CREATE ... CONTENT rejects in/out.
            extra = [p for p in parts if not p.startswith(('"in":', '"out":'))]
            stmt = f"RELATE {rid(row['in'])}->{rid(row['id'])}->{rid(row['out'])}"
            if extra:
                stmt += f" CONTENT {{{', '.join(extra)}}}"
            lines.append(stmt + ";")
        else:
            lines.append(f"CREATE {rid(row['id'])} CONTENT {{{', '.join(parts)}}};")
    return "\n".join(lines) + ("\n" if lines else "")


def files():
    schema = open(os.path.join(CORPUS, "schema.surql"), encoding="utf-8").read()
    out = [("schema.surql", schema)]
    for table, relpath in TABLES:
        out.append((relpath, rows_to_surql(table)))
    return out


def manifest(entries):
    h = hashlib.sha256()
    files = []
    for rel, text in entries:
        data = text.encode("utf-8")
        h.update(rel.encode() + b"\0" + data)
        files.append({"path": rel, "bytes": len(data)})
    return {
        "format": 1,
        "version": h.hexdigest()[:16],
        "load": [f["path"] for f in files],
        "files": files,
        "attribution": (
            "Gäste und Einordnungen: Recherche zur Podcast-Gästekarte (RONZHEIMER., {ungeskriptet}, Jung & Naiv; Runde 3), "
            "Stand 15. Dezember 2026. Folgen: offizielle RSS-Feeds. Läuft mit SurrealDB (Business Source License 1.1)."
        ),
    }


def build_podcast_bundle(podcast):
    eps = query(f"SELECT id FROM episode WHERE podcast = {json.dumps(podcast)};")
    ep_ids = {e["id"] for e in eps}
    edges = query("SELECT in, out FROM appeared_in;")
    person_ids = set()
    app_count = 0
    for edge in edges:
        out_id = edge["out"]["id"] if isinstance(edge["out"], dict) else edge["out"]
        in_id = edge["in"]["id"] if isinstance(edge["in"], dict) else edge["in"]
        if out_id in ep_ids:
            person_ids.add(in_id)
            app_count += 1

    people = [
        p for p in query("SELECT * FROM person ORDER BY name;") if p["id"] in person_ids
    ]
    assessments = query("SELECT * FROM assessment WHERE round = 'web_r3';")
    stances = query("SELECT * FROM stance WHERE round = 'web_r3';")

    by_person = {}
    for a in assessments:
        pid = a.get("person")
        if isinstance(pid, dict):
            pid = pid.get("id")
        if pid in person_ids:
            by_person[pid] = a

    stances_by_person = {}
    stance_count = 0
    for st in stances:
        pid = st.get("person")
        if isinstance(pid, dict):
            pid = pid.get("id")
        pos = (st.get("position") or "").strip()
        if pid not in person_ids or not pos:
            continue
        stance_count += 1
        stances_by_person.setdefault(pid, []).append(
            {
                "topic": st.get("topic") or "sonstiges",
                "axis": st.get("axis"),
                "value": st.get("value"),
                "position": pos,
                "quote": (st.get("quote") or "").strip() or None,
                "date": (st.get("date") or "").strip() or None,
                "source": (st.get("source") or "").strip() or None,
            }
        )

    out_people = []
    for p in people:
        pid = p.get("id") or ""
        a = by_person.get(pid) or {}
        key = pid.split(":", 1)[1] if ":" in pid else pid
        key = key.strip("`")
        st_list = stances_by_person.get(pid, [])
        st_list.sort(
            key=lambda s: (s.get("date") or "", s.get("topic") or ""), reverse=True
        )
        out_people.append(
            {
                "id": pid,
                "key": key,
                "name": a.get("name") or p.get("name") or "",
                "identity": a.get("identity") or p.get("identity") or "",
                "affiliation": a.get("affiliation") or p.get("affiliation") or "",
                "status": a.get("status") or p.get("status") or "n.e.",
                "confidence": a.get("confidence") or p.get("confidence") or "",
                "identity_uncertain": bool(
                    a.get("identity_uncertain", p.get("identity_uncertain", False))
                ),
                "lr": a.get("lr") if a.get("lr") is not None else p.get("lr"),
                "ki": a.get("ki") if a.get("ki") is not None else p.get("ki"),
                "la": a.get("la") if a.get("la") is not None else p.get("la"),
                "evidence": a.get("evidence") or "",
                "note": a.get("note") or "",
                "sources": [s for s in (a.get("sources") or []) if isinstance(s, str)],
                "stances": st_list,
            }
        )
    counts = {
        "person": len(out_people),
        "episode": len(ep_ids),
        "appeared_in": app_count,
        "assessment": len(by_person),
        "stance": stance_count,
    }
    return {"tables": counts, "people": out_people}


def main():
    try:
        entries = files()
        counts_map = {
            table: query(f"SELECT count() FROM {table} GROUP ALL;")[0]["count"]
            for table, _ in TABLES
        }
        viewer_json = json.dumps(
            build_podcast_bundle("ronzheimer"),
            ensure_ascii=False,
            separators=(",", ":"),
        )
        ug_json = json.dumps(
            build_podcast_bundle("ungeskriptet"),
            ensure_ascii=False,
            separators=(",", ":"),
        )
        jn_json = json.dumps(
            build_podcast_bundle("jungundnaiv"),
            ensure_ascii=False,
            separators=(",", ":"),
        )
    except Exception as e:  # noqa: BLE001
        sys.exit(
            f"SurrealDB not reachable ({e}).\n"
            "Starte den Container: docker start ronzheimer-surrealdb\n"
            "oder prüfe ../.surreal-credentials."
        )
    m = manifest(entries)
    mpath = os.path.join(OUT, "manifest.json")
    if "--check" in sys.argv:
        try:
            cur = json.load(open(mpath, encoding="utf-8"))
        except FileNotFoundError:
            sys.exit("kein Datensatz ausgestellt")
        sys.exit(0 if cur.get("version") == m["version"] else "Datensatz ist veraltet")

    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    for rel, text in entries:
        dst = os.path.join(OUT, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        with open(dst, "w", encoding="utf-8") as f:
            f.write(text)
    with open(os.path.join(OUT, "viewer.json"), "w", encoding="utf-8") as f:
        f.write(viewer_json)
    with open(os.path.join(OUT, "ungeskriptet.json"), "w", encoding="utf-8") as f:
        f.write(ug_json)
    with open(os.path.join(OUT, "jungundnaiv.json"), "w", encoding="utf-8") as f:
        f.write(jn_json)
    with open(mpath, "w", encoding="utf-8") as f:
        json.dump(m, f, indent=1, ensure_ascii=False)
        f.write("\n")

    counts = ", ".join(f"{table} {n}" for table, n in counts_map.items())
    print(
        f"{len(entries) + 3} files, version {m['version']} -> {os.path.relpath(OUT)}\n"
        f"viewer.json {len(viewer_json.encode()) // 1024} KiB | "
        f"ungeskriptet.json {len(ug_json.encode()) // 1024} KiB | "
        f"jungundnaiv.json {len(jn_json.encode()) // 1024} KiB\n"
        f"{counts}"
    )


if __name__ == "__main__":
    main()
