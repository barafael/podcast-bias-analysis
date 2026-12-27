#!/usr/bin/env python3
"""The one tool for the corpus database. The SurrealDB database is the source of truth; git holds a
complete text export of it, which the website ships and from which the database can be rebuilt.

    python3 db.py query 'SELECT count() FROM person GROUP ALL;'
    python3 db.py export [--check]        # database -> web/crates/rzapp/public/data/
    python3 db.py restore                 # that export -> an empty database
    python3 db.py add-podcast KEY NAME --host NAME [--feed URL] [--description TEXT]
    python3 db.py import --round r4 --guests guests.jsonl [--podcast KEY --episodes episodes.json]
                         [--date 2026-12-16] [--changed-only] [--dry-run]
    python3 db.py publications FILE.json  # add works and link them to their authors

The connection comes from .surreal-credentials; --db NAME overrides the database.
Standard library only.
"""

import argparse
import base64
import datetime
import hashlib
import json
import os
import re
import sys
import unicodedata
import urllib.error
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "web", "crates", "rzapp", "public", "data")
DB_OVERRIDE = None

# Load order: records before the records and relations that link to them.
TABLES = [
    "podcast",
    "person",
    "episode",
    "publication",
    "standing",
    "stance",
    "audit",
    "appeared_in",
    "hosts",
    "wrote",
]
RELATIONS = {"appeared_in", "hosts", "wrote"}
LINKS = {"person", "podcast", "standing", "mentioned_in", "in", "out"}
DATETIMES = {("episode", "date"), ("standing", "assessed_at"), ("audit", "audited_at")}
COMPUTED = {("standing", "status")}

CORE_AXES = ("ki", "la", "hd")  # confidence is about these; status (schema) only about ki and la for now
OPTIONAL_AXES = ("ip", "ur")  # mostly NONE
LEGACY_AXES = ("lr",)  # only in rounds up to r9; no longer collected
AXES = (*CORE_AXES, *OPTIONAL_AXES, *LEGACY_AXES)
HD_ITEMS = {"spending", "service", "arms", "deterrence", "deployment"}  # stance.item, only with axis hd
CONFIDENCES = {"hoch", "mittel", "niedrig"}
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


# ------------------------------------------------------------------ connection


def config():
    cfg = {}
    with open(os.path.join(HERE, ".surreal-credentials"), encoding="utf-8") as f:
        for line in f:
            if "=" in line:
                k, v = line.strip().split("=", 1)
                cfg[k] = v
    return cfg


def query(sql, db=None):
    """Run statements; returns one result per statement, raises if any failed."""
    c = config()
    req = urllib.request.Request(
        c["SURREAL_URL"] + "/sql", data=sql.encode(), method="POST"
    )
    auth = base64.b64encode(
        f"{c['SURREAL_USER']}:{c['SURREAL_PASS']}".encode()
    ).decode()
    req.add_header("Authorization", "Basic " + auth)
    req.add_header("Accept", "application/json")
    req.add_header("Surreal-NS", c["SURREAL_NS"])
    req.add_header("Surreal-DB", db or DB_OVERRIDE or c["SURREAL_DB"])
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            res = json.loads(r.read())
    except urllib.error.HTTPError as e:
        raise RuntimeError(
            f"HTTP {e.code}: {e.read().decode(errors='replace')}"
        ) from None
    errors = [x for x in res if x.get("status") != "OK"]
    if errors:
        raise RuntimeError(json.dumps(errors[:5], ensure_ascii=False, indent=1))
    return [x.get("result") for x in res]


def transaction(stmts, db=None):
    """All or nothing: a failing statement leaves the database unchanged."""
    if stmts:
        query("BEGIN TRANSACTION;\n" + "\n".join(stmts) + "\nCOMMIT TRANSACTION;", db)


# ------------------------------------------------------------------ records as SurrealQL


def rid(value):
    table, key = value.split(":", 1)
    return f"{table}:`{key.strip('`⟨⟩')}`"


def key_of(value):
    return value.split(":", 1)[1].strip("`⟨⟩")


def literal(table, field, value):
    if (table, field) in DATETIMES:
        return f"d{json.dumps(value)}"
    if field in LINKS:
        return rid(value)
    return json.dumps(value, ensure_ascii=False)


def content(table, row):
    parts = [
        f"{field}: {literal(table, field, row[field])}"
        for field in sorted(row)
        if field not in ("id", "in", "out")
        and (table, field) not in COMPUTED
        and row[field] not in (None, "", [])
    ]
    return "{ " + ", ".join(parts) + " }" if parts else "{}"


def create(table, row):
    if table in RELATIONS:
        stmt = f"RELATE {rid(row['in'])}->{rid(row['id'])}->{rid(row['out'])}"
        body = content(table, row)
        return stmt + (f" CONTENT {body};" if body != "{}" else ";")
    return f"CREATE {rid(row['id'])} CONTENT {content(table, row)};"


def relation(table, person, target, **extra):
    """An edge with a readable, stable ID."""
    return create(
        table,
        {
            "id": f"{table}:{person}__{key_of(target)}",
            "in": f"person:{person}",
            "out": target,
            **extra,
        },
    )


# ------------------------------------------------------------------ export and restore


def export_files():
    with open(os.path.join(HERE, "schema.surql"), encoding="utf-8") as f:
        out = [("schema.surql", f.read(), 0)]
    for table in TABLES:
        rows = sorted(query(f"SELECT * FROM {table};")[0], key=lambda r: r["id"])
        out.append(
            (
                f"data/{table}.surql",
                "".join(create(table, r) + "\n" for r in rows),
                len(rows),
            )
        )
    return out


def manifest(entries):
    h = hashlib.sha256()
    files = []
    for path, text, records in entries:
        data = text.encode()
        h.update(path.encode() + b"\0" + data)
        files.append({"path": path, "bytes": len(data), "records": records})
    podcasts = query(
        "SELECT record::id(id) AS key, name, position FROM podcast ORDER BY position;"
    )[0]
    as_of = query(
        "SELECT VALUE assessed_at FROM standing ORDER BY assessed_at DESC LIMIT 1;"
    )[0]
    return {
        "format": 2,
        "version": h.hexdigest()[:16],
        "as_of": as_of[0][:10] if as_of else "",
        "podcasts": [{"key": p["key"], "name": p["name"]} for p in podcasts],
        "files": files,
    }


def cmd_export(args):
    entries = export_files()
    m = manifest(entries)
    mpath = os.path.join(OUT, "manifest.json")
    if args.check:
        try:
            with open(mpath, encoding="utf-8") as f:
                current = json.load(f)
        except FileNotFoundError:
            sys.exit("kein Export vorhanden")
        if current != m:
            sys.exit("Export ist veraltet: python3 db.py export")
        print(f"Export ist aktuell (Version {m['version']}).")
        return
    for path, text, _ in entries:
        dst = os.path.join(OUT, path)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        with open(dst, "w", encoding="utf-8") as f:
            f.write(text)
    with open(mpath, "w", encoding="utf-8") as f:
        json.dump(m, f, indent=1, ensure_ascii=False)
        f.write("\n")
    print(f"Version {m['version']} -> {os.path.relpath(OUT)}")
    print(", ".join(f"{os.path.basename(p)[:-6]} {n}" for p, _, n in entries[1:]))


def apply_schema(db=None):
    with open(os.path.join(HERE, "schema.surql"), encoding="utf-8") as f:
        query(f.read(), db)


def existing_rows():
    tables = query("INFO FOR DB;")[0]["tables"]
    return sum(len(query(f"SELECT VALUE id FROM `{t}` LIMIT 1;")[0]) for t in tables)


def cmd_restore(_args):
    name = DB_OVERRIDE or config()["SURREAL_DB"]
    query(f"DEFINE DATABASE IF NOT EXISTS `{name}`;")
    if existing_rows():
        sys.exit(f"Datenbank {name} ist nicht leer; restore überschreibt nichts.")
    with open(os.path.join(OUT, "manifest.json"), encoding="utf-8") as f:
        m = json.load(f)
    for entry in m["files"]:
        with open(os.path.join(OUT, entry["path"]), encoding="utf-8") as f:
            text = f.read()
        if entry["path"] == "schema.surql":
            query(text)
            continue
        lines = [line for line in text.split("\n") if line]
        for k in range(0, len(lines), 250):
            transaction(lines[k : k + 250])
        print(f"{entry['path']}: {len(lines)}")


# ------------------------------------------------------------------ importing research


def slug(name):
    s = re.sub(r"\s*\(.*\)", "", name)
    for a, b in (
        ("ä", "ae"),
        ("ö", "oe"),
        ("ü", "ue"),
        ("Ä", "Ae"),
        ("Ö", "Oe"),
        ("Ü", "Ue"),
        ("ß", "ss"),
    ):
        s = s.replace(a, b)
    s = unicodedata.normalize("NFKD", s).encode("ascii", "ignore").decode()
    return re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_")


def without_title(name):
    return re.sub(r"^((Prof|Dr)\.\s*)+", "", name.strip()).strip()


def is_axis(v):
    return v is None or (
        isinstance(v, (int, float)) and not isinstance(v, bool) and -2.0 <= v <= 2.0
    )


def is_url(v):
    return (
        isinstance(v, str)
        and v.startswith(("http://", "https://"))
        and "vertexaisearch.cloud.google.com" not in v
    )


def validate_guest(r):
    """Problems with one research record, as strings (empty when it is fine)."""
    if (
        not isinstance(r, dict)
        or not isinstance(r.get("name"), str)
        or not slug(r["name"])
    ):
        return ["Eintrag ohne Namen"]
    errors = [
        f"Feld {k} fehlt"
        for k in (
            "identity",
            "affiliation",
            "confidence",
            "evidence",
            "note",
            "verified",
            "sources",
            "stances",
            *CORE_AXES,
        )
        if k not in r
    ]
    sources = r.get("sources") or []
    if not isinstance(sources, list) or not all(is_url(s) for s in sources):
        errors.append("sources müssen kanonische http(s)-URLs sein")
        sources = []
    if len(sources) != len(set(sources)):
        errors.append("doppelte URL in sources")
    if not isinstance(r.get("verified") or [], list):
        errors.append("verified ist keine Liste")
    errors += [
        f"ungültiger Wert {a}={r.get(a)!r}" for a in AXES if not is_axis(r.get(a))
    ]
    rated = [a for a in AXES if r.get(a) is not None]
    core_rated = any(r.get(a) is not None for a in CORE_AXES)
    confidence = r.get("confidence")
    if confidence is not None and confidence not in CONFIDENCES:
        errors.append(f"confidence={confidence!r}")
    if core_rated != (confidence is not None):
        errors.append(
            "confidence muss genau dann gesetzt sein, wenn eine Kernachse gesetzt ist"
        )
    if rated and not sources:
        errors.append("Achsenwerte ohne Quelle")
    if rated and not (r.get("evidence") or "").strip():
        errors.append("Achsenwerte ohne Begründung")
    stances = r.get("stances") or []
    if not isinstance(stances, list):
        return errors + ["stances ist keine Liste"]
    for i, s in enumerate(stances, 1):
        if not isinstance(s, dict):
            errors.append(f"Stance {i}: kein Objekt")
            continue
        if s.get("topic") not in TOPICS:
            errors.append(f"Stance {i}: topic={s.get('topic')!r}")
        if not (s.get("position") or "").strip():
            errors.append(f"Stance {i}: position fehlt")
        if s.get("axis") is None:
            if s.get("value") is not None:
                errors.append(f"Stance {i}: value ohne axis")
        elif s["axis"] not in AXES or s.get("value") is None or not is_axis(s["value"]):
            errors.append(f"Stance {i}: axis={s['axis']!r}, value={s.get('value')!r}")
        if (s.get("axis") == "hd") != (s.get("item") is not None):
            errors.append(f"Stance {i}: item genau dann, wenn axis hd ist")
        elif s.get("item") is not None and s["item"] not in HD_ITEMS:
            errors.append(f"Stance {i}: item={s['item']!r}")
        if s.get("source") is not None and s["source"] not in sources:
            errors.append(f"Stance {i}: source fehlt in sources")
    return errors


def standing_rows(person, round_, assessed_at, r):
    """The standing of one research record and its stances, as (table, row)."""
    sid = f"standing:{person}__{round_}"
    yield (
        "standing",
        {
            "id": sid,
            "person": f"person:{person}",
            "round": round_,
            "assessed_at": assessed_at,
            **{a: None if r.get(a) is None else round(float(r[a]), 2) for a in AXES},
            **{
                k: r.get(k)
                for k in ("confidence", "evidence", "note", "verified", "sources")
            },
        },
    )
    for i, s in enumerate(r.get("stances") or [], 1):
        value = s.get("value")
        yield (
            "stance",
            {
                "id": f"stance:{person}__{round_}__{i:02d}",
                "person": f"person:{person}",
                "standing": sid,
                **{
                    k: s.get(k)
                    for k in ("topic", "axis", "item", "position", "quote", "source")
                },
                "value": None if value is None else round(float(value), 2),
                "date": str(s["date"]) if s.get("date") else None,
            },
        )


def comparable(r):
    """What makes two judgements the same, for --changed-only."""

    def clean(v):
        return None if v in ("", []) else v

    return (
        [clean(r.get(k)) for k in (*AXES, "confidence", "evidence", "note", "sources")],
        sorted(
            json.dumps(
                [
                    clean(s.get(k))
                    for k in ("topic", "axis", "item", "value", "position", "quote", "source")
                ]
                + [str(s.get("date") or "")],
                ensure_ascii=False,
            )
            for s in r.get("stances") or []
        ),
    )


def keep_optional(r, previous):
    """A record without the field `ip` or `ur` did not assess that axis, so the previous value stands,
    and so do the marks on unchanged positions. An explicit null removes it."""
    if not previous:
        return r
    for axis in OPTIONAL_AXES:
        if axis in r:
            continue
        marked = {
            s["position"]: s["value"]
            for s in previous["stances"]
            if s.get("axis") == axis
        }
        stances = [
            {**s, "axis": axis, "value": marked[s["position"]]}
            if s.get("axis") is None and s["position"] in marked
            else s
            for s in r.get("stances") or []
        ]
        r = {**r, axis: previous.get(axis), "stances": stances}
    return r


def people_by_slug():
    """Known people by the slug of their name and of every alias."""
    out = {}
    for p in query("SELECT id, name, aliases FROM person;")[0]:
        key = key_of(p["id"])
        for k in (key, *(slug(n) for n in (p["name"], *(p.get("aliases") or [])))):
            out[k] = key
    return out


def person_keys(records, known=None):
    """The database key of each record, found by its `name` (or an alias). Files written before
    December 2026 also carry the key as `person`; it is still accepted and must agree with the name.
    Exits on an unknown person or one that occurs twice."""
    known = known if known is not None else people_by_slug()
    keys, errors = [], []
    for n, r in enumerate(records, 1):
        by_name = known.get(slug(r["name"])) if r.get("name") else None
        by_key = known.get(r["person"]) if r.get("person") else None
        if r.get("person") and by_name and by_name != by_key:
            errors.append(f"Datensatz {n}: name {r['name']!r} passt nicht zu person {r['person']!r}")
        key = by_name or by_key
        if key is None:
            errors.append(f"Datensatz {n}: unbekannte Person {r.get('name') or r.get('person')!r}")
        keys.append(key)
    doubled = sorted({k for k in keys if k and keys.count(k) > 1})
    if doubled:
        errors.append(f"Person mehrfach: {', '.join(doubled)}")
    if errors:
        sys.exit("\n".join(errors))
    return keys


def cmd_import(args):
    if not re.fullmatch(r"[a-z0-9]+", args.round):
        sys.exit("--round: nur Kleinbuchstaben und Ziffern, z. B. r4")
    if bool(args.podcast) != bool(args.episodes):
        sys.exit("--podcast und --episodes gehören zusammen")
    errors, guests = [], []
    with open(args.guests, encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if not line.strip():
                continue
            try:
                r = json.loads(line)
            except ValueError as e:
                errors.append(f"Zeile {n}: ungültiges JSON ({e})")
                continue
            found = validate_guest(r)
            errors += [
                f"Zeile {n} ({r.get('name') if isinstance(r, dict) else '?'}): {e}"
                for e in found
            ]
            if not found:
                guests.append(r)

    known = people_by_slug()
    rows = query(
        "SELECT *, (SELECT * FROM stance WHERE standing = $parent.id) AS stances "
        "FROM standing ORDER BY assessed_at;"
    )[0]
    current = {key_of(s["person"]): s for s in rows}
    taken = set(
        query(
            f"SELECT VALUE person FROM standing WHERE round = {json.dumps(args.round)};"
        )[0]
    )
    newest = {
        key_of(s["person"]): s["at"]
        for s in query(
            "SELECT person, math::max(time::unix(assessed_at)) AS at FROM standing GROUP BY person;"
        )[0]
    }
    assessed = datetime.datetime.fromisoformat(args.date).replace(
        tzinfo=datetime.timezone.utc
    )
    assessed_at = assessed.strftime("%Y-%m-%dT%H:%M:%SZ")

    stmts, seen, counts = (
        [],
        set(),
        {"neu": 0, "aktualisiert": 0, "unverändert": 0, "Folgen": 0, "Auftritte": 0},
    )
    for r in guests:
        key = known.get(slug(r["name"]), slug(r["name"]))
        if key in seen:
            errors.append(f"{r['name']}: kommt mehrfach vor")
            continue
        seen.add(key)
        is_new = key not in known.values()
        r = keep_optional(r, current.get(key))
        if (
            args.changed_only
            and key in current
            and comparable(current[key]) == comparable(r)
        ):
            counts["unverändert"] += 1
            continue
        if f"person:{key}" in taken:
            errors.append(
                f"{r['name']}: hat schon eine Einordnung in Runde {args.round}; neue Runde wählen"
            )
            continue
        if newest.get(key, 0) >= assessed.timestamp():
            errors.append(
                f"{r['name']}: --date {args.date} liegt nicht nach der bisherigen Einordnung"
            )
            continue
        person = {
            "id": f"person:{key}",
            "name": r["name"],
            "identity": r.get("identity"),
            "identity_uncertain": bool(r.get("identity_uncertain")),
            "affiliation": r.get("affiliation"),
        }
        if is_new:
            counts["neu"] += 1
            stmts.append(create("person", person))
        else:
            counts["aktualisiert"] += 1
            fields = ", ".join(
                f"{k} = {json.dumps(person[k], ensure_ascii=False) if person[k] not in (None, '') else 'NONE'}"
                for k in ("identity", "identity_uncertain", "affiliation")
            )
            stmts.append(f"UPDATE {rid(person['id'])} SET {fields};")
        known[slug(r["name"])] = key
        stmts += [
            create(t, row) for t, row in standing_rows(key, args.round, assessed_at, r)
        ]

    if args.podcast:
        podcast = f"podcast:{args.podcast}"
        if not query(f"SELECT VALUE id FROM {rid(podcast)};")[0]:
            errors.append(
                f"Podcast {args.podcast} gibt es nicht (python3 db.py add-podcast …)"
            )
        hosts = set(query(f"SELECT VALUE in FROM hosts WHERE out = {rid(podcast)};")[0])
        have = {e["guid"]: e["id"] for e in query("SELECT id, guid FROM episode;")[0]}
        edges = {
            (e["in"], e["out"]) for e in query("SELECT in, out FROM appeared_in;")[0]
        }
        with open(args.episodes, encoding="utf-8") as f:
            episodes = json.load(f)
        for e in episodes:
            eid = have.get(e["guid"])
            if eid is None:
                eid = f"episode:{args.podcast}_{hashlib.sha256(e['guid'].encode()).hexdigest()[:24]}"
                have[e["guid"]] = eid
                counts["Folgen"] += 1
                stmts.append(
                    create(
                        "episode",
                        {
                            "id": eid,
                            "podcast": podcast,
                            **{
                                k: e.get(k)
                                for k in ("guid", "date", "title", "url", "description")
                            },
                        },
                    )
                )
            for g in e.get("guests") or []:
                name = without_title(g["name"])
                key = known.get(slug(name))
                if key is None:
                    errors.append(
                        f"Folge „{e['title']}“: {name} ist weder bekannt noch im Import"
                    )
                elif (
                    f"person:{key}" not in hosts and (f"person:{key}", eid) not in edges
                ):
                    edges.add((f"person:{key}", eid))
                    counts["Auftritte"] += 1
                    stmts.append(relation("appeared_in", key, eid))

    if errors:
        print("\n".join(f"  X {e}" for e in errors[:80]), file=sys.stderr)
        sys.exit(f"{len(errors)} Fehler, nichts importiert.")
    print(", ".join(f"{k}: {v}" for k, v in counts.items()))
    if args.dry_run:
        print("Probelauf, nichts geschrieben.")
        return
    transaction(stmts)
    print("Importiert. Danach: python3 db.py export")


def cmd_add_podcast(args):
    known = people_by_slug()
    position = len(query("SELECT VALUE id FROM podcast;")[0]) + 1
    pod = f"podcast:{args.key}"
    stmts = [
        create(
            "podcast",
            {
                "id": pod,
                "name": args.name,
                "position": position,
                "feed_url": args.feed,
                "description": args.description,
            },
        )
    ]
    for name in args.host:
        key = known.get(slug(name))
        if key is None:
            key = slug(name)
            stmts.append(create("person", {"id": f"person:{key}", "name": name}))
        stmts.append(relation("hosts", key, pod))
    transaction(stmts)


def cmd_publications(args):
    """[{title, kind, year?, publisher?, url?, authors: [person key]}]"""
    with open(args.file, encoding="utf-8") as f:
        works = json.load(f)
    people = set(people_by_slug().values())
    current = {
        key_of(s["person"]): s["id"]
        for s in query(
            "SELECT id, person, assessed_at FROM standing ORDER BY assessed_at;"
        )[0]
    }
    have = set(query("SELECT VALUE id FROM publication;")[0])
    stmts, errors, n = [], [], 0
    for w in works:
        missing = [a for a in w["authors"] if a not in people]
        if missing or not w["authors"]:
            errors.append(f"{w['title']}: unbekannte Person {missing}")
            continue
        key = f"{slug(w['authors'][0])}__{slug(w['title'])[:60].strip('_')}"
        if f"publication:{key}" in have:
            continue
        have.add(f"publication:{key}")
        n += 1
        stmts.append(
            create(
                "publication",
                {
                    "id": f"publication:{key}",
                    **{
                        k: w.get(k)
                        for k in ("title", "kind", "year", "publisher", "url")
                    },
                },
            )
        )
        for a in w["authors"]:
            stmts.append(
                relation("wrote", a, f"publication:{key}", mentioned_in=current.get(a))
            )
    if errors:
        sys.exit("\n".join(errors))
    transaction(stmts)
    print(f"{n} Publikationen hinzugefügt. Danach: python3 db.py export")


# ------------------------------------------------------------------ audits

OUTCOMES = ("übernommen", "bestätigt", "nicht übernommen", "offen")


def audit_rows(axis, records, round_, audited_at, adopted, rejected):
    """`audit` rows for one blind check of `axis`, from (key, record) pairs of the auditors' JSONL records."""
    for key, r in records:
        previous = r.get("bisher")
        if "bisher" not in r:
            s = query(f"RETURN fn::current_standing(person:{key});")[0]
            if s is None:
                raise ValueError(f"{key}: keine Einordnung")
            previous = s.get(axis)
        value = r.get(axis)
        if key in adopted:
            outcome = "übernommen"
        elif (
            value is not None
            and previous is not None
            and round(abs(value - previous), 2) <= 0.4
        ):
            outcome = "bestätigt"
        elif key in rejected:
            outcome = "nicht übernommen"
        else:
            outcome = "offen"
        evidence = [
            {
                k: v
                for k, v in (
                    ("position", p["position"]),
                    ("date", p.get("date") or None),
                    ("source", p["source"]),
                    ("page_opened", bool(p.get("page_opened"))),
                    ("direction", p.get("direction")),
                )
                if v is not None
            }
            for p in r.get("positions") or []
            if p.get("source") and is_url(p["source"])
        ]
        yield {
            "id": f"audit:{key}__{axis}_{round_}",
            "person": f"person:{key}",
            "axis": axis,
            "round": round_,
            "audited_at": audited_at,
            "previous": None if previous is None else round(float(previous), 2),
            "value": None if value is None else round(float(value), 2),
            "confidence": r.get("confidence") if value is not None else None,
            "reasoning": r["reasoning"],
            "counter_evidence": r.get("counter_evidence"),
            "outcome": outcome,
            "evidence": evidence,
        }


def cmd_audit(args):
    records = [
        json.loads(line)
        for path in args.files
        for line in open(path, encoding="utf-8")
        if line.strip()
    ]
    keys = person_keys(records)
    round_ = (
        args.round
        or 1
        + (
            query(
                f"SELECT VALUE round FROM audit WHERE axis = {json.dumps(args.axis)} ORDER BY round DESC LIMIT 1;"
            )[0]
            or [0]
        )[0]
    )
    split = lambda v: set(filter(None, (v or "").split(",")))  # noqa: E731
    rows = list(
        audit_rows(
            args.axis,
            list(zip(keys, records)),
            round_,
            args.date,
            split(args.adopted),
            split(args.rejected),
        )
    )
    counts = {o: sum(r["outcome"] == o for r in rows) for o in OUTCOMES}
    print(f"Audit {args.axis} Nr. {round_}: {len(rows)} Personen, {counts}")
    if not args.dry_run:
        transaction([create("audit", r) for r in rows])


def main():
    global DB_OVERRIDE
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    ap.add_argument("--db", help="andere Datenbank als in .surreal-credentials")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p = sub.add_parser("query")
    p.add_argument("sql")
    p.set_defaults(
        run=lambda a: print(json.dumps(query(a.sql), ensure_ascii=False, indent=1))
    )
    p = sub.add_parser("export")
    p.add_argument("--check", action="store_true")
    p.set_defaults(run=cmd_export)
    sub.add_parser("restore").set_defaults(run=cmd_restore)
    p = sub.add_parser("add-podcast")
    p.add_argument("key")
    p.add_argument("name")
    p.add_argument("--host", action="append", required=True)
    p.add_argument("--feed")
    p.add_argument("--description")
    p.set_defaults(run=cmd_add_podcast)
    p = sub.add_parser("import")
    p.add_argument("--round", required=True)
    p.add_argument("--guests", required=True)
    p.add_argument("--podcast")
    p.add_argument("--episodes")
    p.add_argument(
        "--date",
        default=datetime.datetime.now(datetime.timezone.utc).strftime(
            "%Y-%m-%dT%H:%M:%S"
        ),
    )
    p.add_argument(
        "--changed-only",
        action="store_true",
        help="nur Personen, deren Einordnung sich geändert hat",
    )
    p.add_argument("--dry-run", action="store_true")
    p.set_defaults(run=cmd_import)
    p = sub.add_parser("audit", help="Ergebnisse einer Blind-Prüfung speichern")
    p.add_argument("axis", choices=AXES)
    p.add_argument("files", nargs="+")
    p.add_argument(
        "--round", type=int, help="Nummer der Prüfung; Standard: die nächste"
    )
    p.add_argument("--date", required=True)
    p.add_argument(
        "--adopted", help="Personen, deren Wert übernommen wurde, kommagetrennt"
    )
    p.add_argument("--rejected", help="Personen, deren Wert nicht übernommen wurde")
    p.add_argument("--dry-run", action="store_true")
    p.set_defaults(run=cmd_audit)
    p = sub.add_parser("publications")
    p.add_argument("file")
    p.set_defaults(run=cmd_publications)
    args = ap.parse_args()
    DB_OVERRIDE = args.db
    args.run(args)


if __name__ == "__main__":
    main()
