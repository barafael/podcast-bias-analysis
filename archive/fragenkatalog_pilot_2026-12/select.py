#!/usr/bin/env python3
"""Sample for the question-list pilot: 10 gap cases, 10 people with thin evidence, 10 well-documented people without a political office."""
import glob, json, os, random, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

GAPS = {  # name: why it is in the sample
    "Olaf Scholz": "kein ur trotz Kanzlerschaft im Krieg", "Robert Habeck": "kein ur trotz Ministeramt",
    "Christian Lindner": "kein ur; FDP-la weicht von CHES ab", "Jens Spahn": "kein ur, kein ki",
    "Johann Wadephul": "kein ki", "Roderich Kiesewetter": "kein ki",
    "Bijan Djir-Sarai": "FDP-la weicht von CHES ab", "Christian Dürr": "FDP-la weicht von CHES ab",
    "Peter Tschentscher": "SPD-la weicht von CHES ab", "Isabel Cademartori": "SPD-la weicht von CHES ab",
}
POLITICIAN = re.compile(r"Politiker|MdB|MdL|MdEP|Minister|Abgeordnete|Bürgermeister|Senator|Partei|Vorsitzende",
                        re.I)
rec = os.path.join(HERE, "..", "recalibration_2026-12-20", "results")
r9 = [json.loads(l) for f in sorted(glob.glob(os.path.join(rec, "batch_*.jsonl"))) for l in open(f) if l.strip()]
thin = sorted(r["name"] for r in r9 if r.get("thin"))
rows = db.query("""SELECT name, identity, affiliation, fn::current_standing(id) AS s FROM person
                   WHERE fn::current_standing(id) != NONE ORDER BY name;""")[0]
by = {r["name"]: r for r in rows}
missing = [n for n in GAPS if n not in by]
assert not missing, missing
rng = random.Random(20261222)
thin_pick = rng.sample([n for n in thin if n not in GAPS], 10)
documented = [r["name"] for r in rows if r["s"].get("confidence") in ("hoch", "mittel") and r["name"] not in GAPS
              and r["name"] not in thin and not POLITICIAN.search((r.get("identity") or "") + (r.get("affiliation") or ""))
              and sum(r["s"].get(a) is not None for a in ("ki", "la")) == 2]
doc_pick = rng.sample(documented, 10)
people = ([{"name": n, "group": "Lücke", "why": w} for n, w in GAPS.items()]
          + [{"name": n, "group": "dünn", "why": "in r9 als dünn belegt markiert"} for n in thin_pick]
          + [{"name": n, "group": "gut belegt", "why": "Konfidenz hoch oder mittel, nicht dünn, kein politisches Amt"}
             for n in doc_pick])
for p in people:
    r = by[p["name"]]
    p["identity"], p["affiliation"] = r.get("identity"), r.get("affiliation")
json.dump(people, open(os.path.join(HERE, "people.json"), "w"), ensure_ascii=False, indent=1)
order = people[:]
rng.shuffle(order)  # mix the groups, so a batch does not reveal why someone is in it
os.makedirs(os.path.join(HERE, "batches"), exist_ok=True)
for i in range(3):
    json.dump([{k: p[k] for k in ("name", "identity", "affiliation")} for p in order[i * 10:(i + 1) * 10]],
              open(os.path.join(HERE, "batches", f"batch_{i + 1}.json"), "w"), ensure_ascii=False, indent=1)
print(f"{len(thin)} dünn belegt, {len(documented)} gut belegte Nicht-Politiker; 30 Personen in 3 Dateien")
for p in people: print(f"  {p['group']:10} {p['name']}")
