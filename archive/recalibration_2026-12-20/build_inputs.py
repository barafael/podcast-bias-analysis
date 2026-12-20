#!/usr/bin/env python3
"""Blinded input batches for the r9 re-scoring: everyone with a value on lr, ki or la.

Old numbers are removed from all text fields; stances keep their text but lose axis and value.
    python3 build_inputs.py            # writes batches/batch_NN.json and people.json
"""
import json, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

CORE = ("lr", "ki", "la")
SIGNED = re.compile(r"(?<![\d])[+−-]\s?\d[.,]\d+(?![\d.])")
AXIS_BEFORE = re.compile(r"\b(?:lr|ki|la|ip|ur)(?![a-zäöüß])")
SHORTNUM = re.compile(r"(?<![\d.,])[+−-]?\d{1,2}(?:[.,]\d+)?(?!\d|[.,]\d)")
UNSIGNED = re.compile(r"(?<![\d.,])[0-2][.,]\d{1,2}(?![\d.,])")
AXIS_NUM = re.compile(r"\b(lr|ki|la|ip|ur)\b((?:\s|[:=(/]|von\b|auf\b|bei\b)*)[+−-]?\d+(?:[.,]\d+)?(?![\d.])")
hits = 0

def blind(text):
    global hits
    if not text:
        return text
    text, n1 = SIGNED.subn("[…]", text)
    text, n2 = AXIS_NUM.subn(lambda m: m.group(1) + m.group(2) + "[…]", text)
    text, n3 = UNSIGNED.subn("[…]", text)
    text = SHORTNUM.sub(lambda m: "[…]" if AXIS_BEFORE.search(text[max(0, m.start() - 20):m.start()]) else m.group(0), text)
    hits += n1 + n2 + n3
    return text

rows = db.query("""
  SELECT id, name, identity, affiliation, fn::current_standing(id) AS s FROM person
  WHERE fn::current_standing(id).lr != NONE OR fn::current_standing(id).ki != NONE
     OR fn::current_standing(id).la != NONE ORDER BY name;""")[0]
people = []
for p in rows:
    s = p["s"]
    stances = db.query(f"SELECT topic, position, quote, date, source FROM stance WHERE standing = {db.rid(s['id'])} ORDER BY id;")[0]
    people.append({
        "person": db.key_of(p["id"]) if hasattr(db, "key_of") else str(p["id"]).split(":", 1)[1],
        "name": p["name"],
        "identity": blind(p.get("identity")),
        "affiliation": blind(p.get("affiliation")),
        "had_value": [ax for ax in CORE if s.get(ax) is not None],
        "evidence": blind(s.get("evidence")),
        "note": blind(s.get("note")),
        "verified": [blind(v) for v in s.get("verified") or []],
        "stances": [{"index": i, **{k: (blind(x.get(k)) if k in ("position", "quote") else x.get(k))
                                     for k in ("topic", "position", "quote", "date", "source")}}
                    for i, x in enumerate(stances)],
    })
random.Random(20261220).shuffle(people)
os.makedirs(os.path.join(HERE, "batches"), exist_ok=True)
n = 0
for i in range(0, len(people), 10):
    n += 1
    json.dump(people[i:i + 10], open(os.path.join(HERE, "batches", f"batch_{n:02d}.json"), "w"), ensure_ascii=False, indent=1)
json.dump([p["person"] for p in people], open(os.path.join(HERE, "people.json"), "w"), ensure_ascii=False)
print(f"{len(people)} Personen, {n} Batches, {hits} Zahlen entfernt")
