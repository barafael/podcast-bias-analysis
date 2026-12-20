"""Overall score per axis vs. the mean of the same person's scored stances on that axis."""
import json, statistics as S, sys
rows = json.load(open(sys.argv[1]))[-1]
out, stats = [], {}
for r in rows:
    for ax in ["lr", "ki", "la", "ip", "ur"]:
        v = r[ax]
        sv = [s["value"] for s in r["st"] if s["axis"] == ax and s["value"] is not None]
        key = ax
        st = stats.setdefault(key, {"value": 0, "with_stance": 0, "same_as_stance": 0, "d": []})
        if v is None:
            if sv: out.append((r["name"], ax, None, sv, "stance ohne Gesamtwert"))
            continue
        st["value"] += 1
        if not sv: continue
        st["with_stance"] += 1
        m = S.mean(sv)
        st["d"].append(v - m)
        if len(sv) == 1 and abs(sv[0] - v) < 1e-9: st["same_as_stance"] += 1
        if abs(v - m) >= 0.5 or (v * m < 0 and abs(v - m) >= 0.3):
            out.append((r["name"], ax, v, sv, r["confidence"]))
for ax, st in stats.items():
    d = st["d"]
    print(f"{ax}: Werte {st['value']}, davon mit Stance {st['with_stance']}, "
          f"nur eine Stance identisch mit Wert {st['same_as_stance']}, "
          f"MAE {S.mean(map(abs,d)):.2f}, Bias {S.mean(d):+.2f}" if d else ax)
print(f"\nAuffällig ({len(out)}):")
for o in sorted(out, key=lambda o: (o[1], o[0])): print(*o, sep=" | ")
