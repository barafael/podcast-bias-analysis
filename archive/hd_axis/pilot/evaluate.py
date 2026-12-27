"""Pilot evaluation for the hawk-dove axis.

    python3 evaluate.py current.json > report.txt

current.json: output of
    python3 ../../../db.py --db experiment_hd query 'SELECT id, name, fn::current_standing(id).{lr,ki,la,ur,ip} AS s FROM person;'
Result files: results_{A,B}_{1,2}.jsonl next to this script.
"""

import glob, json, os, statistics as S, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ITEMS = ["spending", "service", "arms", "deterrence", "deployment"]


def load(rater):
    out = {}
    for path in sorted(glob.glob(os.path.join(HERE, f"results_{rater}_*.jsonl"))):
        for line in open(path, encoding="utf-8"):
            if line.strip():
                r = json.loads(line)
                out[r["person"]] = r
    return out


def computed(r):
    vals = [r["items"].get(i) for i in ITEMS if r["items"].get(i) is not None]
    return round(S.mean(vals), 2) if len(vals) >= 2 else None


def corr(pairs):
    pairs = [(a, b) for a, b in pairs if a is not None and b is not None]
    if len(pairs) < 3:
        return len(pairs), None
    xs, ys = zip(*pairs)
    return len(pairs), round(S.correlation(xs, ys), 2)


def main():
    people = json.load(open(os.path.join(HERE, "people.json"), encoding="utf-8"))
    db = {row["id"].split(":", 1)[1]: row["s"] or {} for row in json.load(open(sys.argv[1]))[0]}
    A, B = load("A"), load("B")
    keys = [p["person"] for p in people]
    missing = [k for k in keys if k not in A or k not in B]
    print(f"Personen {len(keys)}, Ergebnisse A {len(A)}, B {len(B)}, fehlend {missing}\n")
    keys = [k for k in keys if k in A and k in B]

    hd = {}  # consensus: mean of the two computed values where both exist, else the one that exists
    print("Übereinstimmung A gegen B")
    print("  hd (Mittel der Items, mind. 2):", corr((computed(A[k]), computed(B[k])) for k in keys))
    print("  hd_overall:                    ", corr((A[k]["hd_overall"], B[k]["hd_overall"]) for k in keys))
    for i in ITEMS:
        print(f"  {i:11}", corr((A[k]["items"].get(i), B[k]["items"].get(i)) for k in keys))
    print("  Items gegen eigenes hd_overall: A", corr((computed(A[k]), A[k]["hd_overall"]) for k in keys),
          "B", corr((computed(B[k]), B[k]["hd_overall"]) for k in keys))
    diffs = [abs(computed(A[k]) - computed(B[k])) for k in keys if computed(A[k]) is not None and computed(B[k]) is not None]
    if diffs:
        print(f"  mittlere Abweichung {S.mean(diffs):.2f}, größte {max(diffs):.2f}")

    print("\nAbdeckung (hd berechenbar)")
    for name, R in (("A", A), ("B", B)):
        n = sum(computed(R[k]) is not None for k in keys)
        print(f"  {name}: {n}/{len(keys)} = {n / len(keys):.0%}")
    both = sum(computed(A[k]) is not None and computed(B[k]) is not None for k in keys)
    print(f"  beide: {both}/{len(keys)}")
    for i in ITEMS:
        print(f"  {i:11} A {sum(A[k]['items'].get(i) is not None for k in keys):2}  B {sum(B[k]['items'].get(i) is not None for k in keys):2}")

    for k in keys:
        a, b = computed(A[k]), computed(B[k])
        v = [x for x in (a, b) if x is not None]
        hd[k] = round(S.mean(v), 2) if v else None

    print("\nhd (Konsens) gegen bestehende Achsen")
    for ax in ["lr", "ki", "la", "ur", "ip"]:
        print(f"  {ax}:", corr((hd[k], db.get(k, {}).get(ax)) for k in keys))

    print("\nJe Person: hd_A hd_B overall_A overall_B | lr ki la ur")
    f = lambda x: "  -  " if x is None else f"{x:+.2f}"
    for k in sorted(keys, key=lambda k: (hd[k] is None, hd[k] or 0)):
        d = db.get(k, {})
        print(f"  {A[k]['name'][:26]:26} {f(computed(A[k]))} {f(computed(B[k]))} {f(A[k]['hd_overall'])} {f(B[k]['hd_overall'])}"
              f" | {f(d.get('lr'))} {f(d.get('ki'))} {f(d.get('la'))} {f(d.get('ur'))}")
    json.dump(hd, open(os.path.join(HERE, "consensus.json"), "w"), indent=1)


main()
