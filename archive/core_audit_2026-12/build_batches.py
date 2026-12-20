#!/usr/bin/env python3
"""Blind batches for the core-axis audit by another model family (December 2026).

Sample: everyone with a core value who appeared in Jung & Naiv (never blind-audited on lr/ki/la), plus a seeded random
20 each from RONZHEIMER. and {ungeskriptet} among those not in Jung & Naiv. A batch entry holds only what identifies
the person: name, the short identity and affiliation from the database, and the titles of their episodes. No values,
no evidence, no sources.
"""
import json, os, random, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(os.path.dirname(HERE)))
import db  # noqa: E402

rows = db.query("""
  SELECT name, identity, affiliation, fn::current_standing(id) AS s,
    (SELECT out.podcast.name AS podcast, out.title AS title, time::format(out.date, '%Y-%m-%d') AS date
       FROM ->appeared_in ORDER BY date) AS episodes
  FROM person WHERE fn::current_standing(id).lr != NONE OR fn::current_standing(id).ki != NONE
     OR fn::current_standing(id).la != NONE ORDER BY name;""")[0]
pods = lambda r: {e["podcast"] for e in r["episodes"]}  # noqa: E731
jn = [r for r in rows if "Jung & Naiv" in pods(r)]
rng = random.Random(20261221)
others = []
for name in ("RONZHEIMER.", "{ungeskriptet}"):
    pool = [r for r in rows if name in pods(r) and r not in jn and r not in others]
    others += rng.sample(pool, 20)
people = jn + others
rng.shuffle(people)
entry = lambda r: {"name": r["name"], "identity": r.get("identity"), "affiliation": r.get("affiliation"),  # noqa: E731
                   "episodes": [{k: e[k] for k in ("podcast", "date", "title")} for e in r["episodes"]][:3]}
os.makedirs(os.path.join(HERE, "batches"), exist_ok=True)
n = 0
for i in range(0, len(people), 10):
    n += 1
    json.dump([entry(r) for r in people[i:i + 10]], open(os.path.join(HERE, "batches", f"batch_{n:02d}.json"), "w"),
              ensure_ascii=False, indent=1)
json.dump({"jungundnaiv": sorted(r["name"] for r in jn), "other": sorted(r["name"] for r in others)},
          open(os.path.join(HERE, "people.json"), "w"), ensure_ascii=False, indent=1)
print(f"{len(people)} Personen ({len(jn)} Jung & Naiv, {len(others)} andere), {n} Batches")
