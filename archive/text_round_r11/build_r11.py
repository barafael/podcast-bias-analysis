"""Builds round r11: the current standing of every person whose texts were rewritten, with the new texts.

    python3 archive/text_round_r11/build_r11.py [--db NAME] > archive/text_round_r11/r11.jsonl 2> archive/text_round_r11/check.txt

Only evidence and note change (out/*.jsonl, rewritten after INSTRUCTIONS.md). Values, sources, positions and facts are
carried over from the current standing; links–rechts is dropped from the standing and from its positions, as in r10.
Checks per person (written to stderr): every number of the other axes that was in the old text is still there, no axis
code is left, and the text did not shrink by more than the removed links–rechts parts plausibly explain.
"""

import glob, json, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", ".."))
CODE = re.compile(r"\b(lr|ki|la|hd|ip|ur)\b")
RECAL = "Neu kalibriert an den Parteipositionen des Chapel Hill Expert Survey 2024 (20.12.2026)"
NUM = re.compile(r"[−+-]?\d+[.,]\d")


def db(sql, dbname):
    cmd = [sys.executable, os.path.join(ROOT, "db.py")] + (["--db", dbname] if dbname else []) + ["query", sql]
    return json.loads(subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)


def nums(text):
    return sorted(re.sub(r"^[+]", "", n.replace(",", ".").replace("−", "-")) for n in NUM.findall(text or ""))


def lr_nums(text):
    """Numbers that belong to links–rechts in the old text (they may go)."""
    out = []
    for m in re.finditer(r"\blr\b.{0,40}?(?=\b(?:ki|la|hd|ip|ur)\b|[;:\n)]|\. |$)", text or ""):
        out += nums(m.group(0))
    return out


def main():
    import argparse

    ap = argparse.ArgumentParser()
    ap.add_argument("--db")
    args = ap.parse_args()
    new = {}
    for p in sorted(glob.glob(os.path.join(HERE, "out", "*.jsonl"))):
        for line in open(p, encoding="utf-8"):
            if line.strip():
                r = json.loads(line)
                new[r["name"]] = r
    old = {}
    for p in sorted(glob.glob(os.path.join(HERE, "in", "*.jsonl"))):
        for line in open(p, encoding="utf-8"):
            if line.strip():
                r = json.loads(line)
                old[r["name"]] = r
    missing = sorted(set(old) - set(new))
    rows = db(
        "SELECT name, identity, identity_uncertain, affiliation, fn::current_standing(id) AS s "
        "FROM person WHERE fn::current_standing(id) != NONE;",
        args.db,
    )[0]
    by_standing = {}
    for st in db("SELECT <string> standing AS sid, topic, axis, item, value, position, quote, date, source FROM stance;", args.db)[0]:
        by_standing.setdefault(st.pop("sid"), []).append(st)
    for row in rows:
        row["st"] = by_standing.get(str(row["s"]["id"]), [])
    flags = []
    for row in sorted(rows, key=lambda r: r["name"]):
        n = new.get(row["name"])
        if not n:
            continue
        s, o = row["s"], old[row["name"]]
        n = dict(n)
        n["note"] = n["note"].replace(RECAL + ": übrige Werte unverändert.", RECAL + ".")
        n["evidence"] = n["evidence"].replace("ein vorsichtiger Wert bei arms", "ein vorsichtiger Wert bei Waffenlieferungen")
        if RECAL in o["note"] and "Neu kalibriert" not in n["note"]:
            n["note"] = (n["note"].rstrip() + " " + RECAL + ".").strip()
        for field in ("evidence", "note"):
            before, after = o[field], n[field]
            if CODE.search(after):
                flags.append(f"{row['name']}: Kürzel übrig in {field}: {CODE.findall(after)}")
            lost = list(nums(before))
            for x in nums(after):
                if x in lost:
                    lost.remove(x)
            for x in lr_nums(before):
                if x in lost:
                    lost.remove(x)
            if lost:
                flags.append(f"{row['name']}: Zahl(en) fehlen in {field}: {lost}")
            if before and len(after) < 0.6 * len(before):
                flags.append(f"{row['name']}: {field} um {100 - round(100 * len(after) / len(before))} % kürzer")
        stances = []
        for st in row["st"] or []:
            st = {k: v for k, v in st.items() if v is not None}
            if st.get("axis") == "lr":
                st.pop("axis"), st.pop("value", None)
            stances.append({"quote": None, "date": None, "source": None, "axis": None, "value": None, **st})
        print(json.dumps({
            "name": row["name"], "identity": row.get("identity"), "identity_uncertain": bool(row.get("identity_uncertain")),
            "affiliation": row.get("affiliation"),
            "ki": s.get("ki"), "la": s.get("la"), "hd": s.get("hd"), "ip": s.get("ip"), "ur": s.get("ur"),
            "confidence": s.get("confidence") if any(s.get(x) is not None for x in ("ki", "la", "hd")) else None,
            "evidence": n["evidence"], "note": n["note"], "verified": s.get("verified") or [],
            "sources": s.get("sources") or [], "stances": stances,
        }, ensure_ascii=False))
    print(f"umgeschrieben: {len(new)}, fehlen: {missing}", file=sys.stderr)
    print("\n".join(flags) or "keine Auffälligkeiten", file=sys.stderr)


main()
