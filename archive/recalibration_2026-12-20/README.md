# Neukalibrierung der Kernachsen an CHES 2024 (Runde r9), 20. Dezember 2026

Der Abgleich in [`../validation_2026-12-19/`](../validation_2026-12-19/README.md) zeigte: Die Datenbank ordnet die
Parteien wie der Chapel Hill Expert Survey 2024 (CHES), aber ihre Skala war um etwa 20 % gestreckt, Union und FDP lagen
auf links–rechts zu weit rechts und die FDP auf liberal–autoritär zu weit autoritär. Ursache waren die Bezugspunkte in
den Anleitungen (Merz +1,1, Lindner +1,1 …), die aus der ersten Runde stammten. Hier wurden die Bezugspunkte durch die
CHES-Parteiwerte ersetzt und alle 309 Personen mit Werten auf `lr`, `ki` oder `la` neu eingeordnet, **nur aus den
gespeicherten Belegen, ohne neue Recherche**. `ip` und `ur` sind unverändert.

## Bezugspunkte

`anchors.py` → `anchors.json`, `anchors_table.md`: CHES 2024 (`CHES_2024_final_v2.csv`), deutsche Parteien,
`(x − 5) / 2,5`, `lrgen` → `lr`, `lrecon` → `ki`, `galtan` → `la`.

| Partei | links–rechts | kollektivistisch–individualistisch | liberal–autoritär |
|---|---|---|---|
| Die Linke | −1.4 | −1.5 | −1.1 |
| Grüne | −0.8 | −0.7 | −1.4 |
| SPD | −0.6 | −0.6 | −0.6 |
| BSW | −0.6 | −0.9 | +0.8 |
| FDP | +0.4 | +1.0 | −0.7 |
| CDU | +0.6 | +0.6 | +0.6 |
| Freie Wähler | +0.7 | +0.6 | +0.7 |
| CSU | +1.0 | +0.7 | +1.0 |
| AfD | +1.7 | +1.1 | +1.8 |

Die neue Anleitung [`../research/INSTRUCTIONS_R9.md`](../research/INSTRUCTIONS_R9.md) setzt diese Tabelle ein und regelt:
Ein Parteiwert ist der Durchschnitt der Partei, Mitglieder weichen nach eigenen Belegen davon ab; alle Personen werden im
deutschen Parteienspektrum verortet, auch ausländische (vorher: „im jeweiligen nationalen Spektrum“).

## Ablauf

1. `build_inputs.py` → `batches/batch_01…31.json`: je Person Identität, Zugehörigkeit, Begründung, Notiz, geprüfte Fakten
   und Positionen, **ohne alte Zahlenwerte** (713 Zahlen aus den Texten entfernt, auch ganzzahlige aus Runde 1/2 und Angaben
   wie „nahe Friedrich Merz +1,1“). Zufällig gemischt, damit kein Batch nur aus Politikern besteht.
2. 31 unabhängige Einordnungen (Subagenten, ohne Web, ohne Zugriff auf Datenbank, Repository oder Website) →
   `results/batch_*.jsonl`, geprüft mit `check_results.py`. Jede Position wurde zusätzlich einzeln auf ihrer Achse
   eingeordnet (785 Markierungen), sodass Positionen erstmals nicht einfach den Gesamtwert wiederholen.
3. Streuungsprüfung: 40 Personen (geschichtet nach Zahl der bisher belegten Achsen) ein zweites Mal, in anderer
   Zusammensetzung → `batches/sample_*.json`, `results/sample_*.jsonl`, `noise.py`.
4. `compare.py` (alt gegen neu, Markierungen in `flags.json`), Durchsicht, `decisions.json`.
5. `build_r9.py` → `r9.jsonl`, Import als Runde `r9` in vier Teilen (`r9_parts/`; die ganze Datei überschritt die
   Größengrenze des Servers, HTTP 413), danach `db.py export`.

## Ergebnis

**Alt gegen neu** (309 Personen):

| Achse | beide mit Wert | r | Steigung neu ~ alt | mittlere Verschiebung | mittl. \|Δ\| | entfallen | neu |
|---|---|---|---|---|---|---|---|
| `lr` | 198 | 0,99 | 0,83 | −0,09 | 0,22 | 4 | 2 |
| `ki` | 187 | 0,99 | 0,89 | 0,00 | 0,17 | 2 | 0 |
| `la` | 217 | 0,98 | 0,96 | −0,04 | 0,17 | 5 | 5 |

Die Reihenfolge bleibt, die Skala zieht sich auf `lr` wie erwartet zusammen (0,83 ≈ 1/1,19). Beispiele: Merz `lr`
+1,1 → +0,7, Lindner +1,1 → +0,5 und `la` +0,4 → −0,3, Gysi −1,6 → −1,3, Höfgen `ki` −1,8 → −1,2, Klingbeil `la` neu −0,4.

**Gegen CHES** (`../validation_2026-12-19/ches_compare.py`, 44 Abgeordnete):

| Achse | Steigung vorher | Steigung nachher | r nachher |
|---|---|---|---|
| `lr` | 1,19 | 1,02 | 1,00 |
| `ki` | 1,11 | 1,04 | 1,00 |
| `la` | 0,90 | 1,01 | 0,99 |

CDU/CSU-Abgeordnete auf `lr` jetzt +0,66 (CHES +0,63, vorher +0,97), FDP +0,44 (+0,42, vorher +0,90). Weiter abweichend:
FDP auf `la` −0,38 (CHES −0,71; Lindner −0,3, Djir-Sarai −0,2, beide mit belegtem Migrationskurs 2024) und SPD auf `la`
−0,30 (CHES −0,56, n = 4). **Dieser Vergleich prüft jetzt nur noch, ob die Kalibrierung umgesetzt wurde;** unabhängig ist
er nicht mehr, weil CHES in der Anleitung steht.

**Streuung:** Dieselben Belege, zweimal eingeordnet, weichen im Mittel um 0,04 (`lr`), 0,06 (`ki`) und 0,11 (`la`) ab,
nie um 0,5 oder mehr; einmal vergab nur einer der beiden Durchgänge einen Wert. Das ist die Streuung der Einordnung
allein. Die Unsicherheit der Belege selbst ist darin nicht enthalten und größer (Blind-Audits mit eigener Recherche:
etwa 0,1–0,3).

**Durchsicht:** Markiert waren 11 entfallene Werte und 7 Vorzeichenwechsel. Die entfallenen beruhen auf einem einzigen
Thema (Sprave: Waffenrecht), einer Anstellung statt einer Position (Frenzel, Großmann, Lodemann), einer Fremdeinschätzung
(Herrmann `la`) oder nur auf Nahost-Positionen, die zur Achse `ip` gehören (Abu Eid, Abuajwa, Bartov). Die
Vorzeichenwechsel sind die beabsichtigte FDP-Korrektur oder Verschiebungen um höchstens 0,6 um die Null (Gabriel,
Tschentscher, Steinbrück, Huch, Siggelkow). Keine Korrektur nötig (`decisions.json`). Dazu die Stichprobe Merz, Lindner,
Klingbeil, Baerbock, Gysi, Wagenknecht, Frohnmaier, Cotar, Poschardt, Höfgen: Werte und Begründungen schlüssig.

**Konfidenz und Belegdichte:** 81 hoch, 135 mittel, 85 niedrig, 8 jetzt `n.e.` (vorher 98 / 147 / 64). 85 Personen sind
als `thin` markiert: Ihre Belege reichen kaum; sie sind die erste Liste für neue Recherche, am besten nach dem
[Fragenkatalog](../research/FRAGENKATALOG.md). Liste: `python3 -c "import json,glob; [print(g['name']) for f in glob.glob('results/batch_*.jsonl') for g in map(json.loads, open(f)) if g['thin']]"`.

## Grenzen

- Neu eingeordnet hat dieselbe Art von Prüfer, aus denselben Belegen. Fehler in den Belegen bleiben erhalten.
- CHES misst Parteien, nicht Personen; für Parteilose bleibt die Einordnung ein Urteil anhand der beschriebenen Skala.
- Die Verortung ausländischer Personen im deutschen Spektrum ist neu und bei Personen aus den USA oder Israel besonders unsicher.
- Die alte Begründung steht weiter im Text der Einordnung, mit dem Hinweis, dass ihre Zahlen zur alten Skala gehören;
  frühere Runden bleiben als Verlauf erhalten.
