# Experiment: Achse Falke–Taube (`hd`) statt links–rechts, Dezember 2026

`hd` = allgemeine Haltung zu militärischer Gewalt und Abschreckung, berechnet als Mittel aus fünf Items (Verteidigungsausgaben,
Wehrdienst, Waffenlieferungen/-exporte, NATO-Abschreckung, Auslandseinsätze; je −2 Taube … +2 Falke, mindestens zwei
belegt). Anleitung: [`INSTRUCTIONS_HD.md`](INSTRUCTIONS_HD.md). An der Datenbank `personen` ist nichts geändert; gearbeitet
wird in der Datenbank `experiment_hd`.

Anlass: `lr` ist fast vollständig aus `ki` und `la` zusammengesetzt (R² = 0,945, n = 108).

## Pilot (30 Personen, zweimal blind recherchiert)

`pilot/evaluate.py current.json` → `pilot/report.txt`

- Übereinstimmung der beiden Recherchen: r = 0,98 für das berechnete `hd` (n = 24), je Item 0,91–0,98; mittlere
  Abweichung 0,20.
- Abdeckung: 25 von 30 (83 %). Ohne Wert bleiben Thelen, Sprave, Ruhs, Neubauer (nur bei einer Recherche) und Höfgen.
- Unabhängig von den bisherigen Achsen: r mit `lr` 0,18, mit `ki` 0,44, mit `la` −0,15. Tauben auf der Rechten (Carlson,
  Höcke, Krah, Köppel) und Falken auf der linken Mitte (Baerbock, Fücks).
- **Aber:** r mit `ur` 0,92 (n = 17). Ohne das Item Waffenlieferungen sind es noch 0,85. Im Deutschland von 2022–26 sind
  Falke–Taube und die Haltung zur Ukraine nahezu dieselbe Dimension. Die Erwartung, die AfD werde über die Wehrpflicht als
  gemischt erscheinen, hat sich nicht bestätigt: Höcke und Krah lehnen die Wehrpflicht „unter heutigen Bedingungen“ ab.
  Das Kalibrierbeispiel „AfD-Linie ≈ 0“ in der Anleitung ist deshalb zu korrigieren.

## Namentliche Abstimmungen

`votes/votes_hd.py` → `votes/vote_scores.json`, `votes/votes_hd_report.txt` (41 Personen mit Mandat).

- Auslandseinsätze (90 Abstimmungen seit 2017) trennen gut: Linke und BSW −1, AfD um −0,5, alle anderen nahe +1.
  Gegen das Pilot-`hd`: r = 0,70 (n = 13). Größte Abweichung ist Stegner (`hd` −1,0, stimmte allen Mandaten zu).
- Waffenlieferungen und Wehrdienst folgen Regierung gegen Opposition und taugen nicht als Maßstab (Kiesewetter +0,5 bei
  Waffen; Grüne und AfD beide gegen das Wehrdienstgesetz, aus entgegengesetzten Gründen).
- Zur Abschreckung gibt es keine namentlichen Abstimmungen.

## Offen

Ob `hd` Kernachse wird, obwohl `ur` (seit Dezember 2026 als Kernachse beschlossen) dieselbe Dimension weitgehend abbildet.

## Volle Runde (r10), Dezember 2026

- Recherchiert: 354 Personen (30 Pilot, zweifach; 324 einfach, 23 Pakete, Standard-Websuche; Paket 14 teils erweiterte Suche).
- Fragen je Person mit Wert: 0 → 158, 1 → 61, 2 oder mehr → 135. Einen Taube–Falke-Wert bekommt, wer mindestens zwei Fragen belegt hat: 135 Personen (38 %).
- Viele Gäste haben sich nie öffentlich zu militärischen Fragen geäußert; ein Teil der Lücken liegt an der Suche (Spiegel, Zeit, Deutschlandfunk, Welt, DW, YouTube, X nicht erreichbar).
- Entscheidung: Taube–Falke zählt vorerst nicht zum Status; der Status richtet sich nur nach kollektivistisch–individualistisch und liberal–autoritär. Die Konfidenz bezieht weiter alle drei Kernachsen ein.
- Schwache Fälle je Paket: `round/review_notes.md`. Die Werte der verblindeten Recherche bleiben unverändert; die Notizen sind für eine spätere Runde.
- `build_r10.py` erzeugt `r10.jsonl`. Der Import muss in Teilen laufen (der Server nimmt höchstens etwa 1 MB je Anfrage), z. B. drei Teile mit `--round r10 --date …`.
