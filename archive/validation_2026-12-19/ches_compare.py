"""Party members in the database vs. CHES 2024 party positions (0-10 mapped to -2..+2 by (x-5)/2.5).

lrgen -> lr, lrecon -> ki, galtan -> la. Party = latest Bundestag parliamentary group (abgeordnetenwatch, aw_mandates.json); CDU/CSU group -> CHES CDU.
"""
import csv, json, statistics as S
AWPARTY = {"CDU": "CDU", "CSU": "CSU", "SPD": "SPD", "FDP": "FDP", "AfD": "AfD", "BSW": "BSW",
           "DIE LINKE": "DL", "Die Linke": "DL", "BÜNDNIS 90/DIE GRÜNEN": "Grunen", "Bündnis 90/Die Grünen": "Grunen",
           "FREIE WÄHLER": "FW"}
ches = {r["party"]: r for r in csv.DictReader(open("ches/CHES_2024_final_v2.csv", encoding="utf-8")) if r["country"] == "3"}
m = lambda x: round((float(x) - 5) / 2.5, 2)
axes = {"lr": "lrgen", "ki": "lrecon", "la": "galtan"}
rows = {r["name"]: r for r in json.load(open("current.json"))[-1]}
aw = json.load(open("aw_mandates.json"))
ORDER = ["WP21", "WP20", "WP19", "WP18"]
def fraction_party(label):
    l = label.lower()
    for key, p in [("cdu/csu", "CDU"), ("spd", "SPD"), ("fdp", "FDP"), ("afd", "AfD"), ("bsw", "BSW"),
                   ("linke", "DL"), ("grünen", "Grunen")]:
        if key in l: return p
    return None  # fraktionslos
members = {}
for name, ms in aw.items():
    latest = sorted(ms, key=lambda x: ORDER.index(x["wp"]))[0]
    p = fraction_party(latest["fraction"][-1]) if latest["fraction"] else None
    if p: members.setdefault(p, []).append(rows[name])
report = []
for p, ms in sorted(members.items()):
    line = [f"{p} ({len(ms)})"]
    for ax, col in axes.items():
        vs = [r[ax] for r in ms if r[ax] is not None]
        line.append(f"{ax}: CHES {m(ches[p][col]):+.2f} / DB {S.mean(vs):+.2f} (n={len(vs)})" if vs else f"{ax}: CHES {m(ches[p][col]):+.2f} / DB –")
    report.append(" | ".join(line))
    for r in ms:
        d = {ax: (r[ax] - m(ches[p][col])) for ax, col in axes.items() if r[ax] is not None}
        flag = [f"{ax} {r[ax]:+.1f} ({v:+.1f})" for ax, v in d.items() if abs(v) >= 0.8]
        if flag: report.append(f"    {r['name']}: " + ", ".join(flag))
print("\n".join(report))
# CHES party distances vs DB party-mean distances: does the DB order the parties like experts do?
for ax, col in axes.items():
    pts = [(m(ches[p][col]), S.mean([r[ax] for r in ms if r[ax] is not None]))
           for p, ms in members.items() if any(r[ax] is not None for r in ms)]
    if len(pts) > 2:
        print(f"{ax}: r(CHES, DB-Parteimittel) = {S.correlation(*zip(*pts)):.2f}, "
              f"Steigung {S.linear_regression(*zip(*pts)).slope:.2f}, Parteien {len(pts)}")
