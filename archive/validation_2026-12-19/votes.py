"""Roll-call votes of rated people vs. their scores.

Per person and axis: vote score = mean of (direction * (+1 yes / -1 no)) over the selected polls.
Votes mostly follow the parliamentary group, so the useful signal is (a) the ordering across people and
(b) where someone voted against their own group: that is individual evidence the score should reflect.
"""
import json, statistics as S
from collections import Counter, defaultdict
from aw import all_pages
polls = {ax: v for ax, v in json.load(open("polls.json")).items() if not ax.startswith("_")}
rows = {r["name"]: r for r in json.load(open("current.json"))[-1]}
mand = json.load(open("aw_mandates.json"))
mandate_of = {m["mandate"]: name for name, ms in mand.items() for m in ms}
score = defaultdict(lambda: defaultdict(list))
dissent = []
for ax, ps in polls.items():
    for pid, sign in ps.items():
        vs = all_pages("votes", poll=int(pid))
        label = vs[0]["poll"]["label"] if vs else pid
        group = defaultdict(Counter)
        for v in vs:
            group[v["fraction"]["label"] if v.get("fraction") else "?"][v["vote"]] += 1
        for v in vs:
            name = mandate_of.get(v["mandate"]["id"])
            if not name: continue
            g = group[v["fraction"]["label"] if v.get("fraction") else "?"]
            maj = max(("yes", "no", "abstain"), key=lambda k: g[k])
            if v["vote"] in ("yes", "no"):
                score[name][ax].append(sign * (1 if v["vote"] == "yes" else -1))
            if v["vote"] in ("yes", "no", "abstain") and v["vote"] != maj and g[maj] > 5:
                dissent.append((name, ax, label, v["vote"], maj, sign))
out = ["## Abstimmungswert gegen Datenbankwert", ""]
for ax in polls:
    pts = [(S.mean(score[n][ax]), rows[n][ax], n, len(score[n][ax])) for n in score
           if score[n][ax] and rows[n][ax] is not None]
    if ax == "ur":
        out.append("ur: NICHT DEUTBAR. Alle Ukraine-Abstimmungen folgen Regierung gegen Opposition (z. B. Taurus 01/2024:"
                   " SPD, Grüne, FDP geschlossen Nein; Grünen-Antrag 07/2026: Union und SPD geschlossen Nein).")
    elif len(pts) > 2:
        out.append(f"{ax}: n={len(pts)}, Spearman-artig r={S.correlation([p[0] for p in pts], [p[1] for p in pts]):.2f}")
    for a, b, n, k in sorted(pts, key=lambda p: p[0]):
        out.append(f"    {n:32s} Abst. {a:+.2f} ({k})  DB {b:+.1f}")
    missing = [n for n in score if score[n][ax] and rows[n][ax] is None]
    if missing: out.append(f"    ohne DB-Wert, aber {ax}-Abstimmungen: {', '.join(sorted(missing))}")
out += ["", "## Gegen die eigene Fraktion gestimmt (Nichtteilnahme nicht gezählt)", ""]
for d in sorted(dissent):
    out.append(f"{d[0]} | {d[1]} | {d[2]} | stimmte {d[3]}, Fraktion {d[4]} | Ja zeigt {'+' if d[5] > 0 else '-'}")
open("votes_report.txt", "w").write("\n".join(out) + "\n")
print("\n".join(out))
