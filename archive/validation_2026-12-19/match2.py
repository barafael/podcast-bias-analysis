"""Match rated people to Bundestag mandates (WP 18-21) via bulk mandate lists."""
import json, unicodedata
from aw import all_pages
PERIODS = {161: "WP21", 132: "WP20", 111: "WP19", 97: "WP18"}
def norm(s): return unicodedata.normalize("NFC", s).strip().lower()
rows = json.load(open("current.json"))[-1]
names = {norm(r["name"]): r["name"] for r in rows}
out = {}
for pid, wp in PERIODS.items():
    ms = all_pages("candidacies-mandates", parliament_period=pid, type="mandate")
    print(wp, len(ms), "Mandate")
    for m in ms:
        pol = m["politician"]["label"]
        if norm(pol) in names:
            fm = (m.get("fraction_membership") or [{}])
            out.setdefault(names[norm(pol)], []).append({
                "wp": wp, "mandate": m["id"], "politician": m["politician"]["id"],
                "fraction": [f["fraction"]["label"] for f in fm if f.get("fraction")],
                "party": (m.get("party") or {}).get("label")})
json.dump(out, open("aw_mandates.json", "w"), ensure_ascii=False, indent=1)
print(len(out), "Personen mit Bundestagsmandat")
for n, v in sorted(out.items()): print(n, [(x["wp"], x["fraction"]) for x in v])
