# Abgleich mit externen Daten, 19./20. Dezember 2026

Die bisherigen Blind-Audits messen, wie gut zwei Recherchen derselben Art übereinstimmen (Reliabilität), nicht ob die
Werte stimmen (Validität). Hier werden die Werte erstmals mit Daten verglichen, die nicht aus unserer Recherche stammen.
Geändert wurde an der Datenbank nichts; die Befunde sind Prüfaufträge für eine nächste Runde.

| Datei | Inhalt |
|---|---|
| `current.json` | aktuelle Einordnungen aller 617 Personen mit ihren Stances (Abfrage siehe unten) |
| `consistency.py` → `consistency_report.txt` | Gesamtwert gegen Mittel der Stances derselben Achse |
| `aw.py`, `match2.py` → `aw_mandates.json` | Personen mit Bundestagsmandat 2013–2029 (abgeordnetenwatch.de, CC0) |
| `ches/`, `ches_compare.py` → `ches_report.txt` | Parteimitglieder gegen Chapel Hill Expert Survey 2024 |
| `polls.txt` | alle namentlichen Abstimmungen WP 19–21, aus denen `polls.json` ausgewählt ist |
| `polls.json`, `votes.py` → `votes_report.txt` | Namentliche Abstimmungen gegen die Werte |

`aw_cache/` (nicht in Git) hält die API-Antworten. Die API drosselt stark (HTTP 429): Einzelabfragen je Name sind zu
langsam, deshalb werden ganze Mandatslisten je Wahlperiode geladen.

## 1. Gesamtwert gegen Stances

Kein unabhängiger Beleg: Die Stances sind fast immer der Gesamtwert noch einmal. Bei `ur` haben 83 von 90 Werten genau
eine Stance mit demselben Wert, bei `ip` 51 von 52; auf `lr` haben nur 50 von 202 Werten überhaupt eine Stance.
Mittlere Abweichung 0,00–0,10. Die Stances begründen den Wert, sie messen ihn nicht.

Die 13 Fälle mit größerer Abweichung stehen in `consistency_report.txt`. Auffällig sind Wagenknecht (`lr` −0,7, einzige
`lr`-Stance +0,4), Cotar (`la` +0,5, einzige Stance −1,0), Steinhöfel, Dürr, Petry und Lüning. Gemischte Stances wie bei
Maaßen oder Carlson (−0,4 und +1,6) sind dagegen gewollt.

**Folgerung:** Damit Stances als Messung taugen, braucht jede Achse einen festen Fragenkatalog (etwa 10–15 Themen), den
die Recherche je Person beantwortet oder offen lässt; der Achsenwert wird daraus berechnet.

## 2. Parteien gegen Chapel Hill Expert Survey 2024

CHES (0–10) wird linear umgerechnet: `(x − 5) / 2,5`, `lrgen` → `lr`, `lrecon` → `ki`, `galtan` → `la`. Partei = letzte
Bundestagsfraktion (CDU/CSU → CDU). 44 Personen, 7 Parteien.

| Achse | r (Parteimittel) | Steigung |
|---|---|---|
| `lr` | 0,99 | 1,19 |
| `ki` | 0,99 | 1,11 |
| `la` | 0,97 | 0,90 |

Die Reihenfolge der Parteien stimmt mit dem Expertenurteil überein. Systematische Abweichungen:

- **Rechtsverschiebung bei Union und FDP auf `lr`:** CDU/CSU-Abgeordnete im Mittel +0,97 statt +0,63, FDP +0,90 statt
  +0,42. Die Anker Merz +1,1 und Lindner +1,1 liegen beide deutlich rechts ihrer Partei. Mit eingerechnet: Die Datenbank
  spreizt `lr` insgesamt um etwa 20 %.
- **FDP auf `la`:** Datenbank +0,05, CHES −0,71. Lindner +0,4, Djir-Sarai +0,7. Möglicherweise berechtigt (Migrationskurs
  2024/25), aber zu prüfen; es betrifft die Kalibrierung aller Liberalen.
- **SPD auf `la`:** −0,10 statt −0,56 (n = 3); Grüne liberaler bei CHES (−1,36) als in der Datenbank (−1,04).

Einzelpersonen dürfen von ihrer Partei abweichen; eine gleichgerichtete Abweichung über eine ganze Fraktion ist aber ein
Kalibrierungsbefund, keiner über Einzelne. Vorschlag: die Partei-Anker in den Anleitungen aus CHES ableiten statt aus Runde 3.

## 3. Namentliche Abstimmungen

35 Abstimmungen der Wahlperioden 19–21 mit Richtung je Achse (`polls.json`). Abstimmungswert = Mittel von ±1 über Ja/Nein.

- **`la`** (34 Personen): r = 0,81. **`ki`** (38): r = 0,83. Beides vor allem Parteilinie.
- **`ur` ist nicht deutbar:** Alle Ukraine-Abstimmungen folgen Regierung gegen Opposition (Taurus 01/2024: SPD, Grüne, FDP
  geschlossen Nein; Grünen-Antrag 07/2026: Union und SPD geschlossen Nein). Klingbeil kommt so auf −0,4, Merz auf +0,1.
  Abstimmungen taugen für diese Achse nicht als Maßstab.
- **`ip`:** zu wenige Abstimmungen (BDS 2019, UN 2019).

Echte Abweichungen von der eigenen Fraktion (Nichtteilnahme nicht gezählt) gibt es sechs, alle passen zu den Werten:
Gysi stimmte 2024 für das neue Staatsangehörigkeitsrecht (`la` −1,0), Volkmann, Winkel und Reddig gegen das Rentenpaket
2025 (`ki` +1,0 bis +1,1, rechts vom CDU-Mittel), Frohnmaier gegen den Minijob-Mindestlohn (`ki` +0,9), Kiesewetter
enthielt sich bei der Ablehnung des Schattenflotten-Antrags (`ur` +2,0).

**Lücken, die Abstimmungen füllen könnten:** Ohne `ur`-Wert sind u. a. Scholz, Habeck, Lindner, Spahn, Klöckner, Roth;
ohne `la`-Wert Klingbeil, Wadephul, Stegner, Strack-Zimmermann; ohne `ki`-Wert Spahn, Wadephul, Kiesewetter.

## Erneut ausführen

```bash
cd archive/validation_2026-12-19
python3 ../../db.py query 'LET $cur = (SELECT VALUE fn::current_standing(id) FROM person WHERE fn::current_standing(id) != NONE);
  SELECT id, person.name AS name, round, lr, ki, la, ip, ur, confidence, affiliation,
  (SELECT axis, value, topic, date FROM stance WHERE standing = $parent.id AND axis != NONE) AS st FROM $cur;' > current.json
python3 consistency.py current.json > consistency_report.txt
python3 match2.py && python3 ches_compare.py > ches_report.txt && python3 votes.py
```

## Nach Runde r9 (20. Dezember 2026)

Die Kernachsen wurden an den CHES-Parteiwerten neu ausgerichtet
([`../recalibration_2026-12-20/`](../recalibration_2026-12-20/README.md)). Die Skripte auf dem neuen Stand
(`current_r9.json`; `current.json` bleibt der Stand vor r9):

- **CHES:** Steigung `lr` 1,02, `ki` 1,04, `la` 1,01 (vorher 1,19 / 1,11 / 0,90); CDU/CSU auf `lr` +0,66, FDP +0,44.
  Weiter abweichend: FDP auf `la` −0,38 statt −0,71, SPD auf `la` −0,30 statt −0,56. Weil CHES jetzt in der Anleitung
  steht, ist dieser Vergleich keine unabhängige Prüfung mehr, sondern zeigt nur, dass die Kalibrierung umgesetzt ist.
- **Stances:** Sie wiederholen den Gesamtwert seltener (eine identische Stance: `ki` 39 statt 85, `la` 30 statt 63,
  `lr` 2 statt 33), weil die Neueinordnung jede Position einzeln verortet hat. 66 Abweichungen, die meisten
  „Stance ohne Gesamtwert“: eine einzelne Position wurde verortet, reicht aber nicht für einen Achsenwert. Unabhängig
  sind die Stance-Werte trotzdem nicht; das leistet erst der [Fragenkatalog](../research/FRAGENKATALOG.md).
