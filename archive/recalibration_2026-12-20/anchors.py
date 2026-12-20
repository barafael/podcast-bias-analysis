#!/usr/bin/env python3
"""Reference points for the core axes from the Chapel Hill Expert Survey 2024 (German parties).

CHES 0-10 is mapped linearly onto -2..+2 by (x - 5) / 2.5: lrgen -> lr, lrecon -> ki, galtan -> la.
Also keeps the CHES issue items used by the question catalogue. Writes anchors.json, prints a Markdown table.
"""
import csv, json, os
HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, "..", "validation_2026-12-19", "ches", "CHES_2024_final_v2.csv")
NAMES = {"DL": "Die Linke", "Grunen": "Grüne", "SPD": "SPD", "BSW": "BSW", "FDP": "FDP", "CDU": "CDU",
         "FW": "Freie Wähler", "CSU": "CSU", "AfD": "AfD"}
AXES = {"lr": "lrgen", "ki": "lrecon", "la": "galtan"}
ITEMS = ["redistribution", "spendvtax", "deregulation", "immigrate_policy", "multiculturalism", "civlib_laworder",
         "lgbtq_rights", "womens_rights", "samesex_marriage", "nationalism", "climate_change", "environment",
         "executive_power", "judicial_independence", "protectionism", "eu_position", "eu_russia"]
m = lambda x: round((float(x) - 5) / 2.5, 1)
out = {}
for r in csv.DictReader(open(SRC, encoding="utf-8")):
    if r["country"] != "3":
        continue
    out[NAMES[r["party"]]] = {
        **{ax: m(r[col]) for ax, col in AXES.items()},
        "items": {i: round(float(r[i]), 1) for i in ITEMS if r.get(i, "").strip()},
    }
order = sorted(out, key=lambda p: out[p]["lr"])
json.dump({"source": "CHES 2024 (CHES_2024_final_v2.csv), https://www.chesdata.eu/",
           "mapping": "(x - 5) / 2.5; lrgen -> lr, lrecon -> ki, galtan -> la; items unmapped (0-10)",
           "parties": {p: out[p] for p in order}}, open(os.path.join(HERE, "anchors.json"), "w"),
          ensure_ascii=False, indent=1)
f = lambda v: f"{v:+.1f}".replace("-", "−").replace("+0.0", "0.0")
print("| Partei | links–rechts | kollektivistisch–individualistisch | liberal–autoritär |")
print("|---|---|---|---|")
for p in order:
    print(f"| {p} | {f(out[p]['lr'])} | {f(out[p]['ki'])} | {f(out[p]['la'])} |")
