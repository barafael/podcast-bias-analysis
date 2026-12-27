"""Roll-call votes on military questions, as an outside check for hd.

    cd archive/hd_axis/votes && python3 votes_hd.py

Per person and item: mean of (direction * (+1 yes / -1 no)) over the polls in polls_hd.json.
Uses the abgeordnetenwatch client and mandate list from archive/validation_2026-12-19.
Writes vote_scores.json {name: {item: [score, n]}} and prints dissent from the own group.
"""
import json, os, statistics as S, sys
from collections import Counter, defaultdict

VAL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "validation_2026-12-19")
sys.path.insert(0, VAL)
from aw import all_pages  # noqa: E402

polls = {k: v for k, v in json.load(open("polls_hd.json")).items() if not k.startswith("_")}
mand = json.load(open(os.path.join(VAL, "aw_mandates.json")))
mandate_of = {m["mandate"]: name for name, ms in mand.items() for m in ms}
score = defaultdict(lambda: defaultdict(list))
dissent = []
for item, ps in polls.items():
    for pid, sign in ps.items():
        vs = all_pages("votes", poll=int(pid))
        label = vs[0]["poll"]["label"] if vs else pid
        group = defaultdict(Counter)
        for v in vs:
            group[v["fraction"]["label"] if v.get("fraction") else "?"][v["vote"]] += 1
        for v in vs:
            name = mandate_of.get(v["mandate"]["id"])
            if not name:
                continue
            g = group[v["fraction"]["label"] if v.get("fraction") else "?"]
            maj = max(("yes", "no", "abstain"), key=lambda k: g[k])
            if v["vote"] in ("yes", "no"):
                score[name][item].append(sign * (1 if v["vote"] == "yes" else -1))
            if v["vote"] in ("yes", "no", "abstain") and v["vote"] != maj and g[maj] > 5:
                dissent.append((name, item, label, v["vote"], maj, sign))
out = {n: {i: [round(S.mean(v), 2), len(v)] for i, v in items.items() if v} for n, items in score.items()}
json.dump(out, open("vote_scores.json", "w"), ensure_ascii=False, indent=1, sort_keys=True)
print(f"{len(out)} Personen mit Abstimmungen")
print("\nGegen die eigene Fraktion (Nichtteilnahme nicht gezählt):")
for d in sorted(dissent):
    print(f"  {d[0]} | {d[1]} | {d[2]} | stimmte {d[3]}, Fraktion {d[4]} | Ja zeigt {'+' if d[5] > 0 else '-'}")
